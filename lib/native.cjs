'use strict';

const { existsSync } = require('node:fs');
const { join } = require('node:path');

const packageRoot = join(__dirname, '..');
const binaryName = process.platform === 'win32' ? 'copyfiles-now.exe' : 'copyfiles-now';
const platformArch = `${process.platform}-${process.arch}`;

function candidatePaths() {
  return [
    join(packageRoot, 'native', platformArch, binaryName),
    join(packageRoot, 'target', 'release', binaryName),
    join(packageRoot, 'target', 'debug', binaryName),
  ];
}

function findNativeBinary() {
  return candidatePaths().find((candidate) => existsSync(candidate));
}

function missingBinaryMessage() {
  return [
    `copyfiles-now: native binary not found for ${platformArch}.`,
    '',
    'Tried:',
    ...candidatePaths().map((candidate) => `  - ${candidate}`),
    '',
    'If you are building from source:',
    '  npm run build:native',
  ].join('\n');
}

module.exports = {
  binaryName,
  candidatePaths,
  findNativeBinary,
  missingBinaryMessage,
  platformArch,
};
