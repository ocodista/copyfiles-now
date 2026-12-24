'use strict';

const { existsSync } = require('node:fs');
const { join } = require('node:path');

const targets = ['darwin-arm64', 'darwin-x64', 'linux-x64', 'linux-arm64', 'win32-x64'];
const root = join(__dirname, '..');

const missing = targets.filter((target) => {
  const name = target.startsWith('win32') ? 'copyfiles-now.exe' : 'copyfiles-now';
  return !existsSync(join(root, 'native', target, name));
});

if (missing.length > 0) {
  console.error(`Refusing to publish: missing native binaries for ${missing.join(', ')}.`);
  console.error('Put each binary at native/<platform>-<arch>/copyfiles-now before npm publish.');
  process.exit(1);
}
