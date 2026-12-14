"""Remove a scratch directory tree, read-only files included (issue #60).

`shutil.rmtree(path, ignore_errors=True)` cannot delete the read-only files
git writes under `.git/objects` on Windows, and hides that it failed: every
test fixture that was a git repository stayed in %TEMP% for good, about
22,200 `ep2-*` directories on one machine by 2026-12-05. This clears the
read-only bit and retries instead.

A cleanup that still fails raises, so a test that leaks its fixture shows up
as an error rather than as a slowly filling drive. A file another process
still holds open (a git child that has not exited yet) gets a few short
retries first. `tools/disk_hygiene.py temp` sweeps what a killed run leaves.

Standard library only.
"""

from __future__ import annotations

import os
import shutil
import stat
import time
from pathlib import Path
from typing import Union

RETRIES = 5
RETRY_DELAY_S = 0.2


def _writable_retry(func, path, _exc) -> None:
    """`onexc` handler: clear the read-only bit and run the failed call again.
    Whatever still fails is left for the next pass, then the final check."""
    try:
        os.chmod(path, stat.S_IWRITE)
        func(path)
    except FileNotFoundError:
        pass
    except OSError:
        pass


def force_rmtree(path: Union[str, os.PathLike]) -> None:
    """Remove `path` and everything under it; a missing path is fine.

    Raises OSError naming the path when anything is still there after the
    retries."""
    p = Path(path)
    for attempt in range(RETRIES):
        if not p.exists() and not p.is_symlink():
            return
        if p.is_symlink() or p.is_file():
            try:
                os.chmod(p, stat.S_IWRITE)
                p.unlink()
            except OSError:
                pass
        else:
            shutil.rmtree(p, onexc=_writable_retry)
        if not p.exists() and not p.is_symlink():
            return
        time.sleep(RETRY_DELAY_S * (attempt + 1))
    raise OSError(f"force_rmtree: could not remove {p} (a file still open?)")
