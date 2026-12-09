#!/usr/bin/env node

const { spawn } = require('child_process');
const path = require('path');
const fs = require('fs');

const binName = process.platform === 'win32' ? 'vym.exe' : 'vym';
const binPath = path.join(__dirname, binName);

if (!fs.existsSync(binPath)) {
  console.error(
    `[vym] Binary not found at ${binPath}. Try reinstalling @vyauma/vym or running: node scripts/install.js`
  );
  process.exit(1);
}

const child = spawn(binPath, process.argv.slice(2), { stdio: 'inherit' });

child.on('exit', (code) => {
  process.exit(code ?? 0);
});

child.on('error', (err) => {
  console.error(`[vym] Failed to start binary: ${err.message}`);
  process.exit(1);
});
