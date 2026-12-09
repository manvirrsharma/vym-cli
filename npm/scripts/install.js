#!/usr/bin/env node

const fs = require('fs');
const path = require('path');
const https = require('https');

const pkg = require('../package.json');
const version = process.env.VYM_VERSION || '0.1.0';

function getTarget() {
  const platform = process.platform;
  const arch = process.arch;

  if (platform === 'win32' && arch === 'x64') return 'vym-x86_64-pc-windows-msvc.exe';
  if (platform === 'linux' && arch === 'x64') return 'vym-x86_64-unknown-linux-gnu';
  if (platform === 'darwin' && arch === 'arm64') return 'vym-aarch64-apple-darwin';
  if (platform === 'darwin' && arch === 'x64') return 'vym-x86_64-apple-darwin';

  throw new Error(`Unsupported platform/arch: ${platform}/${arch}`);
}

const binName = process.platform === 'win32' ? 'vym.exe' : 'vym';
const destPath = path.join(__dirname, '..', 'bin', binName);

if (fs.existsSync(destPath)) {
  process.exit(0);
}

const asset = getTarget();
const baseUrl =
  process.env.VYM_RELEASE_BASE_URL ||
  `https://github.com/manvirrsharma/vym-cli/releases/download/v${version}`;
const url = `${baseUrl}/${asset}`;

function download(targetUrl, dest, redirects = 0) {
  if (redirects > 5) {
    console.error('[vym] Too many redirects while downloading binary.');
    process.exit(1);
  }
  https
    .get(targetUrl, (res) => {
      if (res.statusCode >= 300 && res.statusCode < 400 && res.headers.location) {
        return download(res.headers.location, dest, redirects + 1);
      }
      if (res.statusCode !== 200) {
        console.warn(
          `[vym] Binary download skipped (HTTP ${res.statusCode} from ${targetUrl}). Place ${binName} in bin/ or publish release v${version}.`
        );
        process.exit(0);
      }
      const file = fs.createWriteStream(dest);
      res.pipe(file);
      file.on('finish', () => {
        file.close(() => {
          if (process.platform !== 'win32') {
            fs.chmodSync(dest, 0o755);
          }
          console.log(`[vym] Installed ${binName} (v${version})`);
        });
      });
    })
    .on('error', (err) => {
      console.warn(`[vym] Could not download binary: ${err.message}`);
      process.exit(0);
    });
}

download(url, destPath);
