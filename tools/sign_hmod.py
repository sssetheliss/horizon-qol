#!/usr/bin/env python3
"""Sign and verify a Horizon .hmod package using minisign.

Usage:
    python3 tools/sign_hmod.py <asset> --pubkey horizon_qol.pub \
        [--output <asset>.minisig] [--comment "..."] [--github-output]

Environment variables:
    MINISIGN_SECRET_KEY  Required. Contents of the minisign secret .key file
                         (either both lines or just the base64 key line).
    MINISIGN_PASSWORD    Optional. Passphrase for an encrypted secret key.
"""
import argparse
import base64
import binascii
import os
import pathlib
import subprocess
import sys
import tempfile


def read_pubkey(path: pathlib.Path) -> str:
    """Read and validate an Ed25519 minisign public key file."""
    lines = [
        line.strip()
        for line in path.read_text(encoding="utf-8").replace("\r", "").splitlines()
        if line.strip()
    ]
    if len(lines) == 1:
        key_b64 = lines[0]
    elif len(lines) == 2:
        key_b64 = lines[1]
    else:
        raise ValueError(
            f"{path}: expected 1 or 2 non-empty lines in minisign public key file"
        )

    try:
        raw = base64.b64decode(key_b64, validate=True)
    except (binascii.Error, ValueError) as error:
        raise ValueError(f"{path}: public key is not valid base64: {error}") from error

    if len(raw) != 42 or raw[:2] != b"Ed":
        raise ValueError(
            f"{path}: expected a 42-byte Ed25519 minisign public key ('Ed' prefix)"
        )
    return key_b64


def normalize_secret_key(raw: str) -> str:
    """Normalize a minisign secret key payload to 2-line file format."""
    lines = [line.strip() for line in raw.replace("\r", "").splitlines() if line.strip()]
    if not lines:
        raise ValueError("MINISIGN_SECRET_KEY is empty")
    if len(lines) == 1:
        normalized = ["untrusted comment: minisign secret key", lines[0]]
    elif len(lines) == 2:
        normalized = [lines[0], lines[1]]
    else:
        raise ValueError("MINISIGN_SECRET_KEY must contain 1 or 2 non-empty lines")
    return "\n".join(normalized) + "\n"


def format_toml_signature(sig_text: str) -> str:
    """Format a .minisig file's contents as a TOML multiline signature entry."""
    cleaned = sig_text.replace("\r", "").strip()
    return f'signature = """\n{cleaned}\n"""'


def _sanitize_output(text: str, secret_key_raw: str, password: str) -> str:
    sanitized = text.strip()
    for secret in [password, secret_key_raw]:
        if secret:
            for line in secret.replace("\r", "").splitlines():
                token = line.strip()
                if token and not token.startswith("untrusted comment:"):
                    sanitized = sanitized.replace(token, "[REDACTED]")
    return sanitized


def sign_and_verify(
    asset: pathlib.Path,
    pubkey_path: pathlib.Path,
    output: pathlib.Path,
    secret_key_raw: str,
    password: str = "",
    comment: str | None = None,
) -> tuple[str, pathlib.Path]:
    """Sign `asset` with `secret_key_raw` and verify the signature against `pubkey_path`."""
    if not asset.is_file():
        raise FileNotFoundError(f"Asset file not found: {asset}")

    pubkey = read_pubkey(pubkey_path)
    secret_key = normalize_secret_key(secret_key_raw)

    temp_parent = os.environ.get("RUNNER_TEMP") or None
    with tempfile.TemporaryDirectory(dir=temp_parent) as tmpdir:
        os.chmod(tmpdir, 0o700)
        key_file = pathlib.Path(tmpdir) / "minisign.key"
        fd = os.open(
            key_file,
            os.O_WRONLY | os.O_CREAT | os.O_TRUNC,
            0o600,
        )
        try:
            with os.fdopen(fd, "w", encoding="utf-8") as fh:
                fh.write(secret_key)
        except Exception:
            try:
                os.unlink(key_file)
            except OSError:
                pass
            raise

        sign_cmd = [
            "minisign",
            "-S",
            "-s",
            str(key_file),
            "-m",
            str(asset),
            "-x",
            str(output),
        ]
        if comment:
            sign_cmd.extend(["-c", comment])

        sign_proc = subprocess.run(
            sign_cmd,
            input=f"{password}\n",
            text=True,
            capture_output=True,
            check=False,
        )
        if sign_proc.returncode != 0:
            detail = _sanitize_output(
                sign_proc.stderr or sign_proc.stdout,
                secret_key_raw,
                password,
            )
            raise RuntimeError(
                f"minisign signing failed (exit {sign_proc.returncode})"
                + (f": {detail}" if detail else "")
            )

    verify_proc = subprocess.run(
        [
            "minisign",
            "-V",
            "-p",
            str(pubkey_path),
            "-m",
            str(asset),
            "-x",
            str(output),
        ],
        text=True,
        capture_output=True,
        check=False,
    )
    if verify_proc.returncode != 0:
        detail = _sanitize_output(
            verify_proc.stderr or verify_proc.stdout,
            secret_key_raw,
            password,
        )
        raise RuntimeError(
            f"minisign verification failed (exit {verify_proc.returncode})"
            + (f": {detail}" if detail else "")
        )

    return pubkey, output


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Sign and verify a Horizon .hmod package using minisign."
    )
    parser.add_argument("asset", type=pathlib.Path, help="Path to the .hmod file")
    parser.add_argument(
        "--pubkey",
        type=pathlib.Path,
        required=True,
        help="Path to the minisign public key file (e.g. horizon_qol.pub)",
    )
    parser.add_argument(
        "--output",
        type=pathlib.Path,
        default=None,
        help="Output .minisig path (default: <asset>.minisig)",
    )
    parser.add_argument(
        "--comment",
        default=None,
        help="Optional untrusted comment embedded in the signature",
    )
    parser.add_argument(
        "--github-output",
        action="store_true",
        help="Write sig_asset and pubkey outputs to $GITHUB_OUTPUT",
    )
    args = parser.parse_args(argv)

    secret_key_raw = os.environ.get("MINISIGN_SECRET_KEY", "")
    if not secret_key_raw.strip():
        print(
            "::error::MINISIGN_SECRET_KEY secret is not configured. "
            "Add it in repository Settings -> Secrets and variables -> Actions.",
            file=sys.stderr,
        )
        return 1

    password = os.environ.get("MINISIGN_PASSWORD", "")
    output_path = args.output or pathlib.Path(f"{args.asset}.minisig")

    try:
        pubkey, sig_path = sign_and_verify(
            asset=args.asset,
            pubkey_path=args.pubkey,
            output=output_path,
            secret_key_raw=secret_key_raw,
            password=password,
            comment=args.comment,
        )
    except Exception as error:
        print(f"::error::{error}", file=sys.stderr)
        return 1

    if args.github_output:
        gh_output = os.environ.get("GITHUB_OUTPUT")
        if gh_output:
            with open(gh_output, "a", encoding="utf-8") as out:
                out.write(f"sig_asset={sig_path}\n")
                out.write(f"pubkey={pubkey}\n")

    print(f"Signed and verified {args.asset} -> {sig_path} (public key: {pubkey})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
