"""Validate prepared hooks and exercise their exit semantics in an isolated Git fixture."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('binary', type=Path)
args = parser.parse_args()
binary = args.binary.resolve()
root = Path(__file__).resolve().parents[1]
validation_env = dict(os.environ, PRE_COMMIT_HOME=str(root / 'target' / 'integration-hook-cache'))

for command in [('validate-manifest', '.pre-commit-hooks.yaml'), ('validate-config', 'examples/pre-commit-config.yaml')]:
    subprocess.run([sys.executable, '-m', 'pre_commit', *command], cwd=root, env=validation_env, check=True)

with tempfile.TemporaryDirectory(prefix='away-hook-') as temporary:
    fixture = Path(temporary).resolve()
    subprocess.run(['git', 'init', '--quiet', str(fixture)], check=True)
    shutil.copyfile(root / 'examples/pre-commit-config.yaml', fixture / '.pre-commit-config.yaml')
    subprocess.run(['git', '-C', str(fixture), 'add', '.pre-commit-config.yaml'], check=True)
    env = dict(os.environ, PATH=str(binary.parent) + os.pathsep + os.environ.get('PATH', ''), PRE_COMMIT_HOME=str(fixture / '.hook-cache'))
    (fixture / '.gitignore').write_text('.hook-cache/\n')
    (fixture / 'utils.ts').write_text('export const utils = 1;\n')
    (fixture / 'main.ts').write_text("import './utils';\n")
    hook = [sys.executable, '-m', 'pre_commit', 'run', 'away', '--all-files']
    clean = subprocess.run(hook, cwd=fixture, env=env, capture_output=True, text=True)
    assert clean.returncode == 0, clean.stdout + clean.stderr
    (fixture / 'main.ts').write_text("import './Utils';\n")
    problem = subprocess.run(hook, cwd=fixture, env=env, capture_output=True, text=True)
    assert problem.returncode == 1 and 'P003' in problem.stdout, problem.stdout + problem.stderr
    output = fixture / 'away.sarif'
    with output.open('w', encoding='utf-8') as report:
        run = subprocess.run([str(binary), 'scan', str(fixture), '--format', 'sarif', '--target', 'all'], stdout=report)
    assert run.returncode == 1
    assert json.loads(output.read_text())['version'] == '2.1.0'
print('Hook manifest/config, clean exit 0, finding exit 1 and saved SARIF passed.')
