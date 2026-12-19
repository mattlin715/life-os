"""Exercise the standalone A scaffold preparation without building or devices."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
APP = "com.lifeos.review.v15.a"


class AndroidAPackaging(unittest.TestCase):
    def prepare(self, project, original):
        return subprocess.run(
            [sys.executable, str(ROOT / "scripts/prepare-android-a-gradle.py"),
             "--project", str(project), "--preserve-original", str(original)],
            capture_output=True, text=True,
        )

    def fixture(self, directory):
        project = Path(directory) / "project"
        (project / "app").mkdir(parents=True)
        (project / "gradle/wrapper").mkdir(parents=True)
        (project / "gradle.properties").write_text("android.useAndroidX=true\n")
        build = project / "app/build.gradle.kts"
        build.write_text(f'plugins {{\n    id("rust")\n}}\nandroid {{\n'
                         f'    namespace = "{APP}"\n    defaultConfig {{\n'
                         '        manifestPlaceholders["usesCleartextTraffic"] = "true"\n'
                         '    }\n}\nrust {\n    rootDirRel = "../../../"\n}\n')
        return project, Path(directory) / "original", build.read_bytes()

    def test_preparation_preserves_original_and_binds_update_version(self):
        with tempfile.TemporaryDirectory(prefix="android-a-packaging-") as directory:
            project, original, before = self.fixture(directory)
            result = self.prepare(project, original)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual((original / "app/build.gradle.kts").read_bytes(), before)
            config = json.loads((ROOT / "src-tauri/tauri.android-a.conf.json").read_text())
            self.assertEqual((project / "app/tauri.properties").read_text(),
                             f'tauri.android.versionCode={config["bundle"]["android"]["versionCode"]}\n'
                             f'tauri.android.versionName={config["version"]}\n')
            manifest = (project / "app/src/main/AndroidManifest.xml").read_text()
            self.assertIn('android:windowSoftInputMode="adjustResize"', manifest)
            self.assertNotIn("INTERNET", manifest)
            self.assertIn('android:usesCleartextTraffic="false"', manifest)
            self.assertIn('android:allowBackup="false"', manifest)

    def test_a_activity_routes_android_back_to_existing_web_history(self):
        with tempfile.TemporaryDirectory(prefix="android-a-back-") as directory:
            project, original, _ = self.fixture(directory)
            activity = project / "app/src/main/java/com/lifeos/review/v15/a/MainActivity.kt"
            activity.parent.mkdir(parents=True)
            before = b"package com.lifeos.review.v15.a\nclass MainActivity : TauriActivity() {}\n"
            activity.write_bytes(before)
            result = self.prepare(project, original)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            self.assertEqual((original / activity.relative_to(project)).read_bytes(), before)
            self.assertIn(b"override val handleBackNavigation: Boolean = true", activity.read_bytes())
            expected = (ROOT / "src-tauri/android-a/MainActivity.kt").read_bytes()
            self.assertEqual(activity.read_bytes(), expected)
            self.assertIn(b"override val handleBackNavigation: Boolean = true", expected)
            self.assertIn(b"override fun onBackPressed()", expected)
            self.assertIn(b"moveTaskToBack(true)", expected)
            self.assertNotIn(b"super.onBackPressed()", expected)
            self.assertNotIn(b"addJavascriptInterface", expected)

    def test_reentry_refuses_to_replace_preserved_scaffold(self):
        with tempfile.TemporaryDirectory(prefix="android-a-packaging-") as directory:
            project, original, before = self.fixture(directory)
            first = self.prepare(project, original)
            self.assertEqual(first.returncode, 0, first.stdout + first.stderr)
            prepared = (project / "app/build.gradle.kts").read_bytes()
            second = self.prepare(project, original)
            self.assertNotEqual(second.returncode, 0)
            self.assertEqual((project / "app/build.gradle.kts").read_bytes(), prepared)
            self.assertEqual((original / "app/build.gradle.kts").read_bytes(), before)


if __name__ == "__main__":
    unittest.main(verbosity=2)
