from pathlib import Path
import unittest

from tools.python.packaging.release_windows import windows_assets


class WindowsAssetsTest(unittest.TestCase):
    def test_localized_stamps_win_in_either_order(self):
        for folder in ('scene', 'tex'):
            for name in ('pien.png', 'pien_0.png'):
                stamp = Path('assets', folder, name)
                icon = stamp.with_name(name.capitalize())
                self.assertEqual(windows_assets([icon, stamp]), [stamp])
                self.assertEqual(windows_assets([stamp, icon]), [stamp])
                self.assertEqual(windows_assets([icon]), [icon])

    def test_unknown_collisions_fail_before_packing(self):
        with self.assertRaisesRegex(SystemExit, 'Windows asset name collision'):
            windows_assets([Path('assets/scene/Frame.png'), Path('assets/scene/frame.png')])
