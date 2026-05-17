/// <reference types="node" />

import type { ChildProcess } from 'node:child_process';

export interface CopyfilesOptions {
  up?: number | boolean;
  flat?: boolean;
  exclude?: string | string[];
  all?: boolean;
  soft?: boolean;
  error?: boolean;
  verbose?: boolean;
  follow?: boolean;
}

declare function copyFiles(
  args: string[],
  callback: (error?: Error) => void,
): ChildProcess | null;

declare function copyFiles(
  args: string[],
  up: number | boolean,
  callback: (error?: Error) => void,
): ChildProcess | null;

declare function copyFiles(
  args: string[],
  options: CopyfilesOptions,
  callback: (error?: Error) => void,
): ChildProcess | null;

export = copyFiles;
