'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const { mkdtempSync, mkdirSync, readFileSync, readdirSync, writeFileSync } = require('node:fs');
const { tmpdir } = require('node:os');
const path = require('node:path');
const copyfiles = require('../');

function fixture() {
  const cwd = mkdtempSync(path.join(tmpdir(), 'copyfiles-now-api-'));
  mkdirSync(path.join(cwd, 'input', 'other'), { recursive: true });
  return cwd;
}

function withCwd(cwd, fn) {
  const previous = process.cwd();
  process.chdir(cwd);
  return Promise.resolve()
    .then(fn)
    .finally(() => process.chdir(previous));
}

function copy(args, config) {
  return new Promise((resolve, reject) => {
    const callback = (error) => (error ? reject(error) : resolve());
    if (config === undefined) {
      copyfiles(args, callback);
    } else {
      copyfiles(args, config, callback);
    }
  });
}

function write(relativePath, contents) {
  mkdirSync(path.dirname(relativePath), { recursive: true });
  writeFileSync(relativePath, contents);
}

test('copies matching files preserving source-relative paths', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/a.txt', 'a');
    write('input/b.txt', 'b');
    write('input/c.js', 'c');

    await copy(['input/*.txt', 'output']);

    assert.deepEqual(readdirSync('output/input'), ['a.txt', 'b.txt']);
  });
});

test('exclude filters source globs', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/a.txt', 'a');
    write('input/b.txt', 'b');
    write('input/c.js.txt', 'c');
    write('input/d.ps.txt', 'd');

    await copy(['input/*.txt', 'output'], { exclude: ['**/*.js.txt', '**/*.ps.txt'] });

    assert.deepEqual(readdirSync('output/input'), ['a.txt', 'b.txt']);
  });
});

test('all includes dotfiles', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/a.txt', 'a');
    write('input/b.txt', 'b');
    write('input/.c.txt', 'c');

    await copy(['input/*.txt', 'output'], { all: true });

    assert.deepEqual(readdirSync('output/input'), ['.c.txt', 'a.txt', 'b.txt']);
  });
});

test('default globbing excludes dotfiles', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/a.txt', 'a');
    write('input/.c.txt', 'c');

    await copy(['input/*.txt', 'output']);

    assert.deepEqual(readdirSync('output/input'), ['a.txt']);
  });
});

test('soft keeps existing destination files', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    mkdirSync('output/input/other', { recursive: true });
    write('input/a.txt', 'inputA');
    write('output/input/a.txt', 'outputA');
    write('input/b.txt', 'b');
    write('input/other/c.txt', 'inputC');
    write('output/input/other/c.txt', 'outputC');
    write('input/other/d.txt', 'd');

    await copy(['input/**/*.txt', 'output'], { soft: true });

    assert.equal(readFileSync('output/input/a.txt', 'utf8'), 'outputA');
    assert.equal(readFileSync('output/input/b.txt', 'utf8'), 'b');
    assert.equal(readFileSync('output/input/other/c.txt', 'utf8'), 'outputC');
    assert.equal(readFileSync('output/input/other/d.txt', 'utf8'), 'd');
  });
});

test('numeric up strips leading destination components', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/a.txt', 'a');
    write('input/b.txt', 'b');
    write('input/c.js', 'c');

    await copy(['input/*.txt', 'output'], 1);

    assert.deepEqual(readdirSync('output'), ['a.txt', 'b.txt']);
  });
});

test('boolean up flattens destination paths like copyfiles', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/other/a.txt', 'a');
    write('input/b.txt', 'b');
    write('input/other/c.js', 'c');

    await copy(['input/**/*.txt', 'output'], true);

    assert.deepEqual(readdirSync('output'), ['a.txt', 'b.txt']);
  });
});

test('error option fails when nothing is copied', async () => {
  const cwd = fixture();
  await withCwd(cwd, async () => {
    write('input/.c.txt', 'c');

    await assert.rejects(copy(['input/*.txt', 'output'], { error: true }), /no files matched/);
  });
});

test('callback is required', () => {
  assert.throws(() => copyfiles(['input/*.txt', 'output']), /callback is not optional/);
});
