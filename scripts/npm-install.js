// npm wrapper: downloads the prebuilt Rust binary for this platform/arch
// from GitHub Releases. No build step, keeps `npm i -g clobak` instant.
const fs = require('fs');
const path = require('path');
const https = require('https');
const { execSync } = require('child_process');

const VERSION = require('../package.json').version;
const REPO = 'rootmykel/clobak';
const binDir = path.join(__dirname, '..', 'bin');
const binName = process.platform === 'win32' ? 'clobak.exe' : 'clobak';
const dest = path.join(binDir, binName);

function asset() {
  const os = process.platform;
  const arch = process.arch === 'arm64' ? 'aarch64' : 'x86_64';
  if (os === 'darwin') return `clobak-${arch}-apple-darwin.tar.gz`;
  if (os === 'linux') return `clobak-${arch}-unknown-linux-gnu.tar.gz`;
  if (os === 'win32') return `clobak-${arch}-pc-windows-msvc.zip`;
  throw new Error(`Unsupported platform: ${os} ${arch}`);
}

if (fs.existsSync(dest)) { console.log('clobak binary already present'); process.exit(0); }
fs.mkdirSync(binDir, { recursive: true });
const url = `https://github.com/${REPO}/releases/download/v${VERSION}/${asset()}`;
console.log(`Downloading clobak v${VERSION} from ${url} ...`);
const file = fs.createWriteStream(dest + '.tmp');
https.get(url, (res) => {
  if (res.statusCode !== 200) { console.error(`Download failed: ${res.statusCode}. Try: curl -fsSL https://raw.githubusercontent.com/${REPO}/main/install.sh | sh`); process.exit(1); }
  res.pipe(file);
  file.on('finish', () => {
    file.close();
    try {
      if (url.endsWith('.zip')) execSync(`powershell -Command "Expand-Archive -Path '${dest}.tmp' -DestinationPath '${binDir}' -Force"`);
      else execSync(`tar -xzf "${dest}.tmp" -C "${binDir}"`);
      fs.chmodSync(dest, 0o755);
      fs.unlinkSync(dest + '.tmp');
      console.log('clobak installed. Run: clobak login');
    } catch (e) { console.error('Extract failed:', e.message); process.exit(1); }
  });
}).on('error', (e) => { console.error(e.message); process.exit(1); });
