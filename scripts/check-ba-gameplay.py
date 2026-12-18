#!/usr/bin/env python3
"""Run the locked renderer's gameplay regressions with its test dependencies."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def metadata(manifest, *options):
    result = subprocess.run(
        ['cargo', 'metadata', '--manifest-path', str(manifest), '--format-version', '1', *options],
        check=True, capture_output=True, text=True,
    )
    return json.loads(result.stdout)


def main():
    root = Path(__file__).resolve().parents[1]
    app = root / 'src-tauri'
    locked = metadata(app / 'Cargo.toml', '--locked')
    packages = {package['name']: package for package in locked['packages']}
    renderer = Path(packages['prpr']['manifest_path']).parent.parent
    work = Path(tempfile.mkdtemp(prefix='ba-gameplay-', dir=os.environ['RUNNER_TEMP']))
    # Git dependencies omit development dependencies from the application's
    # graph. Make the exact locked sources workspace members for their tests.
    for name in ['prpr', 'prpr-avc']:
        shutil.copytree(renderer / name, work / name,
                        ignore=shutil.ignore_patterns('target', '.git', 'static-lib'))
    (work / 'Cargo.toml').write_text(
        '[workspace]\nmembers=["prpr", "prpr-avc"]\nresolver="2"\n'
        '[profile.release]\nopt-level=3\n', encoding='utf-8',
    )
    shutil.copy2(app / 'Cargo.lock', work / 'Cargo.lock')
    resolved = metadata(work / 'Cargo.toml')
    test_packages = {package['name']: package for package in resolved['packages']}
    for name in ['macroquad', 'miniquad', 'sasa']:
        if test_packages[name]['source'] != packages[name]['source']:
            raise RuntimeError(f'{name} test source differs from the application lock')
    env = {**os.environ, 'CARGO_TARGET_DIR': str(app / 'target')}
    for test_filter in ['block_input', 'block_touch::tests']:
        subprocess.run(
            ['cargo', 'test', '--release', '--locked', '--manifest-path', str(work / 'Cargo.toml'),
             '-p', 'prpr', '--lib', test_filter, '--', '--test-threads=1'],
            check=True, env=env,
        )


if __name__ == '__main__':
    main()
