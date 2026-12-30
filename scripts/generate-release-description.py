#!/usr/bin/env python3
"""Generate the shared Desktop/Mobile release body from published releases and Git history."""
import argparse
import html
import json
import os
from pathlib import Path
import re
import subprocess


TEMPLATE = Path(__file__).with_name('release-description.md')
CHANGELOG_URL = 'https://cmdbookdevelope.github.io/phi-tkc/#/changelog'
CHANGELOG_FILE = Path('CHANGELOG.md')


def git(*args: str, check: bool = True) -> subprocess.CompletedProcess[str]:
    return subprocess.run(['git', *args], check=check, capture_output=True,
                          encoding='utf-8', errors='replace')


def tag_commit(tag: str) -> str | None:
    result = git('rev-parse', '--verify', '--quiet', '--end-of-options', f'refs/tags/{tag}^{{commit}}', check=False)
    return result.stdout.strip() if result.returncode == 0 else None


def releases_for(repo: str) -> list[dict]:
    result = subprocess.run(['gh', 'api', '--paginate', '--slurp', f'repos/{repo}/releases?per_page=100'],
                            check=True, stdout=subprocess.PIPE)
    return [release for page in json.loads(result.stdout) for release in page]


def prior_release(releases: list[dict], tag: str, target: str) -> tuple[str, str] | None:
    def order(release: dict) -> tuple[str, int]:
        return release['published_at'], release['id']

    published = [release for release in releases
                 if not release['draft'] and not release['prerelease'] and release['published_at']]
    current = next((release for release in published if release['tag_name'] == tag), None)
    for release in sorted(published, key=order, reverse=True):
        if release['tag_name'] == tag or (current and order(release) >= order(current)):
            continue
        commit = tag_commit(release['tag_name'])
        if not commit or commit == target:
            continue
        ancestor = git('merge-base', '--is-ancestor', commit, target, check=False)
        if ancestor.returncode == 0:
            return release['tag_name'], commit
        if ancestor.returncode != 1:
            ancestor.check_returncode()
    return None


def markdown_text(value: str) -> str:
    # Commit subjects are data, not trusted HTML, Markdown, or @mentions.
    value = re.sub(r'[\x00-\x1f\x7f]', ' ', value)
    value = re.sub(r'([\\`*_\[\]()~!])', r'\\\1', value)
    return html.escape(value, quote=False).replace('@', '&#64;')


def changelog(repo_url: str, tag: str, target: str, releases: list[dict]) -> str:
    previous = prior_release(releases, tag, target)
    if previous:
        previous_tag, previous_commit = previous
        revision = f'{previous_commit}..{target}'
        heading = f'Changes since **{markdown_text(previous_tag)}** · [Compare on GitHub]({repo_url}/compare/{previous_commit}...{target}).'
    else:
        revision = target
        heading = 'First release on this history — all commits through this release.'

    # Unlike GitHub's comparison API, a local, non-shallow log includes every
    # commit even if the range contains more than one API page.
    lines = git('log', '--topo-order', '--format=%H%x09%s', revision, '--').stdout.split('\n')
    entries = []
    for line in lines:
        if not line:
            continue
        sha, _, subject = line.partition('\t')
        entries.append(f'- [`{sha[:12]}`]({repo_url}/commit/{sha}) {markdown_text(subject) or "(no subject)"}')
    return '\n'.join(['## Changelog', '', f'Changelog at {CHANGELOG_URL}', '', heading, '',
                      *(entries or ['No new commits.'])])


def version_changelog(path: Path, version: str) -> str | None:
    """Extract the `## <version>` section from CHANGELOG.md, up to the next `## ` heading."""
    if not path.is_file():
        return None
    lines = path.read_text(encoding='utf-8').splitlines()
    collecting = False
    section: list[str] = []
    for line in lines:
        if line.strip() == f'## {version}':
            collecting = True
            continue
        if collecting and line.startswith('## '):
            break
        if collecting:
            section.append(line)
    text = '\n'.join(section).strip()
    return text or None


def render(repo_url: str, version: str, tag: str, sha: str, releases: list[dict], existing: bool = False) -> str:
    if git('rev-parse', '--is-shallow-repository').stdout.strip() != 'false':
        raise ValueError('Release changelog requires a full Git checkout (fetch-depth: 0)')
    if not re.fullmatch(r'[0-9][0-9A-Za-z.+-]*', version):
        raise ValueError('Invalid release version')
    if not re.fullmatch(r'[0-9a-f]{40}', sha):
        raise ValueError('Invalid workflow commit SHA')
    target = tag_commit(tag)
    if existing and not target:
        raise ValueError(f'Cannot add packages to a missing release tag: {tag}')
    if target is None:
        target = git('rev-parse', '--verify', f'{sha}^{{commit}}').stdout.strip()
    elif not existing and target != sha:
        raise ValueError(f'Release tag {tag} already points at a different commit')
    sections = [TEMPLATE.read_text(encoding='utf-8').strip(),
                f'Source: [`{target[:12]}`]({repo_url}/commit/{target}) · Version `v{version}`.']
    notes = version_changelog(CHANGELOG_FILE, version)
    if notes:
        sections.append(f'## 本版更新\n\n{notes}')
    sections.append(changelog(repo_url, tag, target, releases))
    return '\n\n'.join(sections) + '\n'


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--version', required=True)
    parser.add_argument('--tag', required=True)
    parser.add_argument('--sha', required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    try:
        repo = os.environ['GITHUB_REPOSITORY']
        repo_url = f'{os.environ["GITHUB_SERVER_URL"].rstrip("/")}/{repo}'
        text = render(repo_url, args.version, args.tag, args.sha, releases_for(repo),
                      existing=bool(os.environ.get('REQUESTED_RELEASE_TAG')))
        args.output.write_text(text, encoding='utf-8')
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        parser.exit(1, f'{error}\n')
