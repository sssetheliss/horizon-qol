#!/usr/bin/env python3
"""Unit and integration tests for tools/sign_hmod.py and horizon_qol.pub."""
import base64
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

TOOLS_DIR = pathlib.Path(__file__).resolve().parent
ROOT = TOOLS_DIR.parent
if str(TOOLS_DIR) not in sys.path:
    sys.path.insert(0, str(TOOLS_DIR))

import sign_hmod  # noqa: E402

EXPECTED_PUBKEY = "RWS0zvBSb4+E2gT2nuCEXA0HHNdRJu2AlJvFLaEMl/IMYApzRrDGD2WE"
EXPECTED_KEY_ID = "DA848F6F52F0CEB4"


class SignHmodUnitTests(unittest.TestCase):
    def test_repo_pubkey_is_valid(self) -> None:
        pubkey_path = ROOT / "horizon_qol.pub"
        self.assertTrue(pubkey_path.is_file(), "horizon_qol.pub must exist")
        key_b64 = sign_hmod.read_pubkey(pubkey_path)
        self.assertEqual(key_b64, EXPECTED_PUBKEY)

        raw = base64.b64decode(key_b64, validate=True)
        self.assertEqual(len(raw), 42)
        self.assertEqual(raw[:2], b"Ed")
        key_id = raw[2:10][::-1].hex().upper()
        self.assertEqual(key_id, EXPECTED_KEY_ID)

    def test_read_pubkey_accepts_single_line(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            pub = pathlib.Path(tmpdir) / "single.pub"
            pub.write_text(f"{EXPECTED_PUBKEY}\n", encoding="utf-8")
            self.assertEqual(sign_hmod.read_pubkey(pub), EXPECTED_PUBKEY)

    def test_read_pubkey_rejects_invalid(self) -> None:
        cases = [
            "",
            "not-base64!!!",
            base64.b64encode(b"Ed" + b"\x00" * 10).decode("ascii"),
            base64.b64encode(b"XX" + b"\x00" * 40).decode("ascii"),
            "comment 1\ncomment 2\nextra line\n",
        ]
        with tempfile.TemporaryDirectory() as tmpdir:
            for idx, content in enumerate(cases):
                pub = pathlib.Path(tmpdir) / f"bad_{idx}.pub"
                pub.write_text(content, encoding="utf-8")
                with self.subTest(idx=idx), self.assertRaises(ValueError):
                    sign_hmod.read_pubkey(pub)

    def test_normalize_secret_key(self) -> None:
        two_line = "untrusted comment: custom comment\r\nKEYDATA==\r\n\r\n"
        self.assertEqual(
            sign_hmod.normalize_secret_key(two_line),
            "untrusted comment: custom comment\nKEYDATA==\n",
        )

        one_line = "\n  KEYDATA==  \r\n"
        self.assertEqual(
            sign_hmod.normalize_secret_key(one_line),
            "untrusted comment: minisign secret key\nKEYDATA==\n",
        )

        with self.assertRaises(ValueError):
            sign_hmod.normalize_secret_key("   \r\n  ")

        with self.assertRaises(ValueError):
            sign_hmod.normalize_secret_key("line1\nline2\nline3\n")

    def test_format_toml_signature(self) -> None:
        raw_sig = "line1\r\nline2\r\nline3\r\nline4\r\n"
        self.assertEqual(
            sign_hmod.format_toml_signature(raw_sig),
            'signature = """\nline1\nline2\nline3\nline4\n"""',
        )


@unittest.skipUnless(shutil.which("minisign"), "minisign not installed")
class SignHmodIntegrationTests(unittest.TestCase):
    def _generate_keypair(
        self, directory: pathlib.Path, name: str, password: str | None
    ) -> tuple[pathlib.Path, pathlib.Path]:
        pub = directory / f"{name}.pub"
        sec = directory / f"{name}.key"
        cmd = ["minisign", "-G", "-f", "-p", str(pub), "-s", str(sec)]
        if password is None:
            cmd.append("-W")
            proc = subprocess.run(cmd, text=True, capture_output=True, check=False)
        else:
            proc = subprocess.run(
                cmd,
                input=f"{password}\n{password}\n",
                text=True,
                capture_output=True,
                check=False,
            )
        self.assertEqual(proc.returncode, 0, proc.stderr or proc.stdout)
        return pub, sec

    def test_sign_and_verify_unencrypted_key(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            pub, sec = self._generate_keypair(tmp, "unenc", password=None)
            asset = tmp / "horizon_qol-test.hmod"
            asset.write_bytes(b"horizon-qol-test-payload")
            sig = tmp / "horizon_qol-test.hmod.minisig"

            returned_pub, returned_sig = sign_hmod.sign_and_verify(
                asset=asset,
                pubkey_path=pub,
                output=sig,
                secret_key_raw=sec.read_text(encoding="utf-8"),
                password="",
                comment="Horizon QoL test package",
            )
            self.assertEqual(returned_sig, sig)
            self.assertTrue(sig.is_file())
            self.assertEqual(returned_pub, sign_hmod.read_pubkey(pub))

            verify = subprocess.run(
                ["minisign", "-V", "-p", str(pub), "-m", str(asset), "-x", str(sig)],
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(verify.returncode, 0, verify.stderr or verify.stdout)

    def test_sign_and_verify_password_protected_key(self) -> None:
        with tempfile.TemporaryDirectory() as tmpdir:
            tmp = pathlib.Path(tmpdir)
            pub, sec = self._generate_keypair(tmp, "enc", password="test-pass")
            other_pub, _ = self._generate_keypair(tmp, "other", password=None)
            asset = tmp / "horizon_qol-test.hmod"
            asset.write_bytes(b"horizon-qol-encrypted-payload")
            sig = tmp / "horizon_qol-test.hmod.minisig"
            sec_text = sec.read_text(encoding="utf-8")

            returned_pub, returned_sig = sign_hmod.sign_and_verify(
                asset=asset,
                pubkey_path=pub,
                output=sig,
                secret_key_raw=sec_text,
                password="test-pass",
                comment="Horizon QoL encrypted test package",
            )
            self.assertEqual(returned_sig, sig)
            self.assertEqual(returned_pub, sign_hmod.read_pubkey(pub))

            verify = subprocess.run(
                ["minisign", "-V", "-p", str(pub), "-m", str(asset), "-x", str(sig)],
                text=True,
                capture_output=True,
                check=False,
            )
            self.assertEqual(verify.returncode, 0, verify.stderr or verify.stdout)

            with self.assertRaises(RuntimeError):
                sign_hmod.sign_and_verify(
                    asset=asset,
                    pubkey_path=pub,
                    output=tmp / "bad_pw.minisig",
                    secret_key_raw=sec_text,
                    password="wrong-pass",
                )

            with self.assertRaises(RuntimeError):
                sign_hmod.sign_and_verify(
                    asset=asset,
                    pubkey_path=other_pub,
                    output=tmp / "bad_pub.minisig",
                    secret_key_raw=sec_text,
                    password="test-pass",
                )


if __name__ == "__main__":
    unittest.main()
