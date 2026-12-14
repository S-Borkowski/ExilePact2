"""tools/force_rmtree.py removes git's read-only files and says when it cannot
(issue #60)."""

from __future__ import annotations

import os
import shutil
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
import force_rmtree as fr  # noqa: E402


class ForceRmtreeTest(unittest.TestCase):
    def setUp(self):
        self.base = Path(tempfile.mkdtemp(prefix="ep2-force-rmtree-"))
        self.addCleanup(fr.force_rmtree, self.base)

    def test_a_git_repository_is_removed(self):
        repo = self.base / "repo"
        repo.mkdir()
        subprocess.run(["git", "init", "-q"], cwd=repo, check=True)
        (repo / "f.txt").write_text("x", encoding="utf-8")
        subprocess.run(["git", "add", "f.txt"], cwd=repo, check=True)
        subprocess.run(["git", "-c", "user.email=t@example.com", "-c", "user.name=t",
                        "commit", "-q", "-m", "x"], cwd=repo, check=True)
        objects = [p for p in (repo / ".git" / "objects").rglob("*") if p.is_file()]
        self.assertTrue(objects)
        # Control: the read-only bit is what rmtree(ignore_errors=True) trips on.
        os.chmod(objects[0], stat.S_IREAD)
        if os.name == "nt":
            shutil.rmtree(repo, ignore_errors=True)
            self.assertTrue(repo.exists(), "control: plain rmtree should leave the read-only object")
        fr.force_rmtree(repo)
        self.assertFalse(repo.exists())

    def test_a_missing_path_is_fine(self):
        fr.force_rmtree(self.base / "never-made")

    def test_a_failure_raises_instead_of_hiding(self):
        stuck = self.base / "stuck"
        stuck.mkdir()
        with mock.patch.object(fr.shutil, "rmtree"), mock.patch.object(fr, "RETRY_DELAY_S", 0):
            with self.assertRaises(OSError) as ctx:
                fr.force_rmtree(stuck)
        self.assertIn("stuck", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()
