#!/usr/bin/env python3
"""Run with: python3 scripts/test-release-description.py"""
import os
from pathlib import Path
import runpy
import subprocess
import tempfile
import unittest


GENERATOR = runpy.run_path(str(Path(__file__).with_name('generate-release-description.py')))
render = GENERATOR['render']
REPO_URL = 'https://github.com/example/Phi-TKC'


class ReleaseDescriptionTest(unittest.TestCase):
    def setUp(self):
        workspace = tempfile.TemporaryDirectory()
        self.addCleanup(workspace.cleanup)
        old_cwd = os.getcwd()
        self.addCleanup(os.chdir, old_cwd)
        os.chdir(workspace.name)
        self.git('init', '-q', '-b', 'main')
        self.git('config', 'user.name', 'Release Test')
        self.git('config', 'user.email', 'test@example.invalid')
        self.git('config', 'commit.gpgsign', 'false')
        self.git('config', 'tag.gpgsign', 'false')
        self.git('config', 'core.hooksPath', str(Path(workspace.name)/'no-hooks'))

    def git(self, *args, data=None):
        return subprocess.run(['git', *args], input=data, text=True, encoding='utf-8',
                              capture_output=True, check=True).stdout.strip()

    def commit(self, subject):
        self.git('commit', '--allow-empty', '-qm', subject)
        return self.git('rev-parse', 'HEAD')

    @staticmethod
    def release(tag, number, *, draft=False, prerelease=False):
        return {'tag_name': tag, 'id': number, 'draft': draft, 'prerelease': prerelease,
                'published_at': f'2026-12-{number:02d}T12:00:00Z'}

    def test_uses_published_ancestor_not_newer_tag_or_unmerged_release(self):
        first = self.commit('previous release')
        self.git('tag', '-a', 'v1.4.4-old', '-m', 'Release 1.4.4')
        self.git('checkout', '-qb', 'other')
        separate = self.commit('other branch release')
        self.git('tag', 'other-release')
        self.git('checkout', '-q', 'main')
        middle = self.commit('中文 `literal` <tag> [subject] @someone')
        self.git('tag', 'unpublished-tag')
        self.git('tag', 'prerelease')
        self.git('checkout', '-qb', 'feature')
        merged = self.commit('merged feature')
        self.git('checkout', '-q', 'main')
        self.git('merge', '-q', '--no-ff', 'feature', '-m', 'merge feature')
        head = self.git('rev-parse', 'HEAD')
        result = render(REPO_URL, '1.4.5', 'v1.4.5-new', head,
                        [self.release('other-release', 4), self.release('prerelease', 3, prerelease=True),
                         self.release('v1.4.4-old', 1)])
        self.assertIn('Changelog at https://cmdbookdevelope.github.io/phi-tkc/#/changelog', result)
        self.assertIn('Changes since **v1.4.4-old**', result)
        self.assertIn(f'/compare/{first}...{head}', result)
        for sha in (middle, merged, head):
            self.assertIn(f'[`{sha[:12]}`]({REPO_URL}/commit/{sha})', result)
        self.assertNotIn(f'/commit/{separate}', result)
        self.assertNotIn(f'/commit/{first}', result)
        self.assertIn(r'中文 \`literal\` &lt;tag&gt; \[subject\] &#64;someone', result)

    def test_existing_release_always_uses_original_tag_and_previous_publication(self):
        self.commit('old version')
        self.git('tag', 'old-version')
        self.commit('late release from earlier history')
        self.git('tag', 'older-commit-but-later-publication')
        target = self.commit('released change')
        tag = f'v1.4.5-{target[:7]}'
        self.git('tag', tag)
        packager = self.commit('packaging-only retry')
        old = self.release('old-version', 1)
        original = render(REPO_URL, '1.4.5', tag, target, [old])
        self.assertEqual(original, render(REPO_URL, '1.4.5', tag, packager,
                                         [old, self.release(tag, 2), self.release('older-commit-but-later-publication', 3)],
                                         existing=True))
        self.assertNotIn('packaging-only retry', original)
        with self.assertRaisesRegex(ValueError, 'missing release tag'):
            render(REPO_URL, '1.4.5', 'missing', packager, [old], existing=True)

    def test_first_release_includes_more_than_a_github_api_page(self):
        tree = self.git('mktree', data='')
        parent = self.git('commit-tree', tree, '-m', 'root subject')
        root_sha = parent
        for index in range(260):
            parent = self.git('commit-tree', tree, '-p', parent, '-m', f'change {index}')
        result = render(REPO_URL, '1.0.0', 'v1.0.0', parent, [self.release('draft-tag', 1, draft=True)])
        self.assertIn('First release', result)
        self.assertIn(f'/commit/{root_sha}) root subject', result)
        self.assertEqual(sum(line.startswith('- [`') for line in result.splitlines()), 261)

    def test_version_changelog_section_is_added_before_generated_commits(self):
        head = self.commit('docker image')
        Path('CHANGELOG.md').write_text(
            '# 更新日志\n\n## 1.5.6\n\n### 新增\n\n- **Docker 镜像**\n\n## 1.5.5\n\n- old\n',
            encoding='utf-8',
        )
        result = render(REPO_URL, '1.5.6', 'v1.5.6-test', head, [])
        self.assertIn('## 本版更新\n\n### 新增\n\n- **Docker 镜像**', result)
        self.assertNotIn('- old', result)
        self.assertLess(result.index('## 本版更新'), result.index('## Changelog'))


if __name__ == '__main__':
    unittest.main()
