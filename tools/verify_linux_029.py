"""Fetch the Linux benchmark for one exact commit. Never tag or publish."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]
REPO = "nexa4-id/nexa-runtime"
BRANCH = "feature/nexa-0.29-performance"
WORKFLOW = ".github/workflows/native-bootstrap.yml"


def get(path):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}/{path}"], cwd=ROOT))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--push", action="store_true", help="push current HEAD to the performance branch")
    group.add_argument("--commit", default="HEAD", help="inspect an existing run")
    args = parser.parse_args()
    sha = subprocess.check_output(["git", "rev-parse", "--verify", "--end-of-options",
                                   args.commit + "^{commit}"], cwd=ROOT, text=True).strip()
    if args.push:
        branch = subprocess.check_output(["git", "branch", "--show-current"], cwd=ROOT, text=True).strip()
        if branch != BRANCH:
            sys.exit("Switch to " + BRANCH)
        subprocess.run(["git", "push", "https://github.com/" + REPO + ".git",
                        sha + ":refs/heads/" + BRANCH], cwd=ROOT, check=True)
    print("Checking", sha, flush=True)
    for _ in range(24 if args.push else 1):
        items = get("actions/runs?event=push&head_sha=" + sha)["workflow_runs"]
        run = next((r for r in items if r["path"] == WORKFLOW and r["head_sha"] == sha
                    and r["head_branch"] == BRANCH), None)
        if run:
            break
        if args.push:
            time.sleep(5)
    else:
        sys.exit("No matching benchmark workflow for " + sha)
    print(run["html_url"], flush=True)
    rid = str(run["id"])
    for _ in range(180):
        jobs = get(f"actions/runs/{rid}/jobs?per_page=100")["jobs"]
        job = next((j for j in jobs if j["name"] == "benchmark"), None)
        if job and job["status"] == "completed":
            break
        time.sleep(15)
    else:
        sys.exit("Benchmark pending. Re-run without --push to check again.")
    print(job["html_url"], job["conclusion"], flush=True)
    dest = ROOT / "target" / "native-029" / (rid + "-" + str(time.time_ns()))
    dest.mkdir(parents=True)
    subprocess.run(["gh", "run", "download", rid, "-R", REPO, "-n", "native-029-linux-x64",
                    "-D", dest], cwd=ROOT, check=True)
    print(dest, flush=True)
    subprocess.run([sys.executable, ROOT / "benchmarks/check_029.py", dest,
                    "--linux-release"], cwd=ROOT, check=True)
    if job["conclusion"] != "success":
        sys.exit("Inspect failed benchmark job before proceeding.")


if __name__ == "__main__":
    try:
        main()
    except subprocess.CalledProcessError as exc:
        sys.exit(exc.returncode)
