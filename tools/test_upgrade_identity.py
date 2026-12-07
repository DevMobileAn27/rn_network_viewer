"""Protect the installed Flutter-to-Rust React Native upgrade contract."""
import io
import plistlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
import release
ROOT=Path(__file__).resolve().parents[1]
class UpgradeIdentity(unittest.TestCase):
    def test_identity_checks_with_windows_cp1252_default_encoding(self):
        original_open=io.open
        def windows_open(file, mode='r', buffering=-1, encoding=None, *args, **kwargs):
            if 'b' not in mode and encoding in (None, 'locale'):
                encoding='cp1252'
            return original_open(file, mode, buffering, encoding, *args, **kwargs)
        with patch('io.open', side_effect=windows_open):
            self.test_existing_ids_names_feeds_and_signing_keys_are_preserved()
            self.test_ci_uses_existing_secret_names_and_publishes_only_drafts()

    def test_existing_ids_names_feeds_and_signing_keys_are_preserved(self):
        meta=release.metadata(ROOT)
        self.assertEqual(meta['identifier'],'dev.quocan.rnNetworkViewer')
        self.assertEqual(meta['public_key'],'LJAyUhVXTEyly+UC71Naq9360mMTV6+X9XSLRxzlm58=')
        self.assertEqual(meta['public_key'],(ROOT/'updates/macos_ed25519.pub').read_text(encoding='utf-8').strip())
        self.assertEqual((ROOT/'native/windows_dsa_pub.pem').read_bytes(),(ROOT/'updates/windows_dsa_pub.pem').read_bytes())
        self.assertGreater(tuple(map(int,meta['version'].split('.'))),(0,1,7))
        self.assertGreater(meta['build'],8)
        self.assertEqual(release.REPOSITORY,'https://github.com/DevMobileAn27/rn_network_viewer')
        source=(ROOT/'src/updater.rs').read_text(encoding='utf-8')
        self.assertIn('https://github.com/DevMobileAn27/rn_network_viewer/releases/latest/download/appcast-{platform}.xml',source)
        installer=(ROOT/'packaging/windows.iss').read_text(encoding='utf-8')
        for text in ['AppId={{41411C45-9022-4189-B2D5-4D4484C32376}','AppName=RN Network Viewer','DefaultDirName={localappdata}\\Programs\\RN Network Viewer','rn_network_viewer.exe']:
            self.assertIn(text,installer)
        with tempfile.TemporaryDirectory() as folder:
            folder=Path(folder);binary=folder/'binary';binary.write_bytes(b'inert')
            app=release.stage(ROOT,meta,'macos-arm64',binary,folder/'stage')
            info=plistlib.loads((app/'Contents/Info.plist').read_bytes())
            self.assertEqual(app.name,'RN Network Viewer.app')
            self.assertEqual(info['CFBundleIdentifier'],meta['identifier'])
            self.assertEqual(info['SUPublicEDKey'],meta['public_key'])
    def test_ci_uses_existing_secret_names_and_publishes_only_drafts(self):
        workflow=(ROOT/'.github/workflows/checks.yml').read_text(encoding='utf-8')
        for name in ['MACOS_UPDATE_PRIVATE_KEY','WINDOWS_UPDATE_PRIVATE_KEY','appcast-*.xml','tools/draft_release.py']:
            self.assertIn(name,workflow)
        script=(ROOT/'tools/draft_release.py').read_text(encoding='utf-8')
        self.assertIn("'--draft'",script)
        self.assertNotIn("'--latest'",script)
if __name__=='__main__':unittest.main()
