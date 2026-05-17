'use strict';

const { spawn } = require('node:child_process');
const { homedir } = require('node:os');
const { findNativeBinary, missingBinaryMessage } = require('./lib/native.cjs');

function normalizeArgs(args) {
  if (!Array.isArray(args) || !args.every((item) => typeof item === 'string')) {
    throw new TypeError('copyfiles-now: args must be an array of strings');
  }

  if (args.length < 2) {
    throw new Error('copyfiles-now: expected one or more source paths and one destination directory');
  }

  return args.map(expandHome);
}

function expandHome(value) {
  if (value === '~') return homedir();
  if (value.startsWith('~/')) return `${homedir()}${value.slice(1)}`;
  return value;
}

function normalizeConfig(config, callback) {
  if (typeof config === 'function') {
    return { config: { up: 0 }, callback: config };
  }

  if (typeof callback !== 'function') {
    throw new Error('callback is not optional');
  }

  if (typeof config === 'number' || typeof config === 'boolean') {
    return { config: { up: config }, callback };
  }

  if (config === undefined || config === null) {
    return { config: { up: 0 }, callback };
  }

  if (typeof config !== 'object') {
    return { config: { up: config }, callback };
  }

  return { config, callback };
}

function toStringArray(name, value) {
  if (value === undefined) return [];
  if (typeof value === 'string') return [value];
  if (Array.isArray(value) && value.every((item) => typeof item === 'string')) return value;
  throw new TypeError(`copyfiles-now: ${name} must be a string or an array of strings`);
}

function buildNativeArgs(args, config) {
  const nativeArgs = [];
  const up = config.up;

  if (config.flat || up === true) {
    nativeArgs.push('--flat');
  } else if (typeof up === 'number') {
    nativeArgs.push('--up', String(up));
  }

  for (const excluded of toStringArray('exclude', config.exclude)) {
    nativeArgs.push('--exclude', excluded);
  }

  if (config.all) nativeArgs.push('--all');
  if (config.soft) nativeArgs.push('--soft');
  if (config.error) nativeArgs.push('--error');
  if (config.verbose) nativeArgs.push('--verbose');
  if (config.follow) nativeArgs.push('--follow');

  nativeArgs.push(...args);
  return nativeArgs;
}

function errorFromProcess(stderr, status, signal) {
  const message = stderr.trim() || `native process exited with status ${status ?? 'null'} signal ${signal ?? 'null'}`;
  return new Error(message.replace(/^copyfiles-now:\s*/, ''));
}

function copyFiles(args, config, callback) {
  const normalized = normalizeConfig(config, callback);
  const binary = findNativeBinary();

  if (!binary) {
    queueMicrotask(() => normalized.callback(new Error(missingBinaryMessage())));
    return null;
  }

  const nativeArgs = buildNativeArgs(normalizeArgs(args), normalized.config);
  const child = spawn(binary, nativeArgs, { stdio: ['ignore', 'ignore', 'pipe'] });
  let stderr = '';

  child.stderr.setEncoding('utf8');
  child.stderr.on('data', (chunk) => {
    stderr += chunk;
  });

  child.once('error', (error) => normalized.callback(error));
  child.once('close', (status, signal) => {
    if (status === 0) {
      normalized.callback();
      return;
    }

    normalized.callback(errorFromProcess(stderr, status, signal));
  });

  return child;
}

module.exports = copyFiles;
