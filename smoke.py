import subprocess
import sys
import tempfile
from pathlib import Path

binary = Path(sys.argv[1]).resolve()


def run(*args):
    return subprocess.check_output([binary, *args], cwd=work, text=True, timeout=10)


with tempfile.TemporaryDirectory() as work:
    note = Path(work, 'notes.txt')
    note.write_bytes(b'first\x00version')
    run('save', str(note))
    note.write_bytes(b'edited')
    run('restore', str(note), '1')
    assert note.read_bytes() == b'first\x00version'
