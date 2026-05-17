#!/usr/bin/env node
'use strict';

const { spawnSync } = require('node:child_process');
const { basename } = require('node:path');
const { findNativeBinary, missingBinaryMessage } = require('../lib/native.cjs');

const binary = findNativeBinary();

if (!binary) {
  console.error(missingBinaryMessage());
  process.exit(1);
}

const invokedAs = basename(process.argv[1] || 'copyfiles-now');
const env = { ...process.env, COPYFILES_NOW_BIN_ALIAS: invokedAs };
const result = spawnSync(binary, process.argv.slice(2), { stdio: 'inherit', env });

if (result.error) {
  console.error(`copyfiles-now: failed to launch native binary: ${result.error.message}`);
  process.exit(1);
}

process.exit(result.status ?? 0);
