#!/usr/bin/env node
const { spawnSync } = require('child_process');
const path = require('path');
const bin = path.join(__dirname, process.platform === 'win32' ? 'clobak.exe' : 'clobak');
const r = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' });
process.exit(r.status ?? 1);
