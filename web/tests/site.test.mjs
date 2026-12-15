import { strict as assert } from 'node:assert';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

const html = readFileSync(new URL('../dist/index.html', import.meta.url), 'utf8');

test('both installers match the documented commands', () => {
  const readme = readFileSync(new URL('../../README.md', import.meta.url), 'utf8');
  const commands = readme.match(/^(?:curl |powershell ).+$/gm);
  assert.equal(commands.length, 2);
  for (const command of commands) {
    assert.ok(html.includes(`<code>${command.replaceAll('"', '&quot;')}</code>`));
  }
});

test('the demo matches cold and warm output from the mixed-language verifier', () => {
  const verifier = readFileSync(new URL('../../examples/mixed-language/verify.sh', import.meta.url), 'utf8');
  const traces = [...html.matchAll(/<samp>(.*?)<\/samp>/gs)].map(([, output]) =>
    output.replaceAll('</span>', '\n').replace(/<[^>]+>/g, '').trim()
  );
  const expected = [...verifier.matchAll(/^(?:miss|hit)=\$\(printf '([^']+)'\)/gm)]
    .map(([, lines]) => lines.replaceAll('\\n', '\n'));
  assert.equal(expected.length, 2);
  assert.deepEqual(traces, expected);
});
