"""Copy only the pinned Git blobs into a new scratch input bundle."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile

from native import REFERENCE

HERE = Path(__file__).resolve().parent
KINDS = ("psyche-belief", "mind-belief", "field-belief")


def git(repo, *args, **kwargs):
    return subprocess.run(
        ["git", "--no-replace-objects", "-C", repo, *args],
        env={"PATH": os.environ["PATH"], "GIT_CONFIG_NOSYSTEM": "1", "HOME": "/nonexistent"},
        check=True,
        **kwargs,
    )


def archive(repo, revision, dest):
    dest.mkdir(mode=0o700)
    with subprocess.Popen(
        ["git", "--no-replace-objects", "-C", repo, "archive", "--format=tar", revision],
        env={"PATH": os.environ["PATH"], "GIT_CONFIG_NOSYSTEM": "1", "HOME": "/nonexistent"},
        stdout=subprocess.PIPE,
    ) as source:
        with tarfile.open(fileobj=source.stdout, mode="r|") as tar:
            tar.extractall(dest, filter="data")
        if source.wait() != 0:
            raise RuntimeError(f"Could not archive {repo} at {revision}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repositories", type=Path, help="directory holding the five local Git clones")
    parser.add_argument("destination", type=Path, help="new directory inside a private /tmp scratch tree")
    args = parser.parse_args()
    dest = args.destination.resolve()
    scratch = dest.parent.stat()
    if (
        not dest.is_relative_to("/tmp") or dest.parent == Path("/tmp")
        or scratch.st_uid != os.getuid() or scratch.st_mode & 0o077
    ):
        parser.error("destination must have a private, caller-owned parent within /tmp")
    repos = args.repositories.resolve()
    pins = json.loads((HERE / "revisions.json").read_text())
    dest.mkdir(mode=0o700)
    ref = dest / "reference"
    ref.mkdir()
    for name in REFERENCE:
        with (ref / f"{name}.datom").open("wb") as out:
            git(repos / "Curriculum", "show", f"{pins['curriculum']}:reference/{name}.datom", stdout=out)
    shutil.copyfile(HERE.parent / "crates/flow-nexus/capsule/configure.datom", dest / "configure.datom")
    archive(repos / "goldragon-persona", pins["persona"], dest / "persona")
    for subject in KINDS:
        target = dest / subject
        target.mkdir()
        for name, commit in pins[subject].items():
            root = target / name
            archive(repos / subject, commit, root)
            # Curriculum reads HEAD for revision provenance; no writable Git remotes are staged.
            (root / ".git").mkdir()
            (root / ".git/HEAD").write_text(commit + "\n")
    shutil.copyfile(HERE / "revisions.json", dest / "revisions.json")


if __name__ == "__main__":
    main()
