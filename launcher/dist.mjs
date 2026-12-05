// Installers for the launcher: node dist.mjs [win] [mac] [linux]
//
// It puts the notebook new ones start from - kubushka.html, as ./build.sh makes
// it - beside the program, and lets electron-builder
// (npm install, once) make the installers into dist/. Without a word it makes
// what this computer can make: on Windows the installer for Windows, on a Mac
// the disk images for a Mac, on Linux the installer for Windows (that needs
// wine), the program for a Mac as zip files (a disk image is made on a Mac
// only), and an AppImage.
//
// Beside them it writes dist/SHA256SUMS: publish it with the installers - a
// launcher that updates itself checks what it fetched against it.
//
// Nothing is signed. Windows and macOS warn before they start a program that
// nobody vouches for; see the README for what that means and how to sign.

import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url)), root = join(here, '..');
if (!existsSync(join(root, 'kubushka.html'))) { console.error('kubushka.html is missing: build the notebook first (./build.sh)'); process.exit(2); }
if (!existsSync(join(here, 'node_modules', 'electron-builder'))) { console.error('electron-builder is missing: run "npm install" in this folder first'); process.exit(2); }

const stage = join(here, 'build', 'templates');
rmSync(stage, { recursive: true, force: true });
mkdirSync(stage, { recursive: true });
copyFileSync(join(root, 'kubushka.html'), join(stage, 'kubushka.html'));

const has = (tool) => spawnSync(process.platform === 'win32' ? 'where' : 'which', [tool], { stdio: 'ignore' }).status === 0;
let wish = process.argv.slice(2).filter((a) => ['win', 'mac', 'linux'].includes(a));
if (!wish.length) wish = process.platform === 'win32' ? ['win'] : process.platform === 'darwin' ? ['mac'] : [...(has('wine') || has('wine64') ? ['win'] : []), 'mac', 'linux'];

let failed = 0;
for (const os of wish) {
  // (a disk image for a Mac can only be made on a Mac)
  const args = os === 'win' ? ['--win'] : os === 'linux' ? ['--linux'] : process.platform === 'darwin' ? ['--mac'] : ['--mac', 'zip', '--x64', '--arm64'];
  console.log(`\n— ${os} —`);
  const r = spawnSync(process.execPath, [join(here, 'node_modules', 'electron-builder', 'cli.js'), ...args, '--publish', 'never'], { cwd: here, stdio: 'inherit', env: { ...process.env, CSC_IDENTITY_AUTO_DISCOVERY: process.env.CSC_LINK || process.env.CSC_NAME ? 'true' : 'false' } });
  if (r.status !== 0) { failed++; console.error(`(${os}: not made)`); }
}
rmSync(stage, { recursive: true, force: true });

// What a release is made of, and the sum of each file: a launcher that fetches a later
// one of itself (update.js) uses nothing whose sum is not the one that is named here.
const out = join(here, 'dist');
const made = existsSync(out) ? readdirSync(out).filter((n) => /^Kubushka-.*\.(exe|AppImage|zip|dmg)$/.test(n)).sort() : [];
if (made.length) {
  writeFileSync(join(out, 'SHA256SUMS'), made.map((n) => createHash('sha256').update(readFileSync(join(out, n))).digest('hex') + '  ' + n + '\n').join(''));
  console.log(`\nSHA256SUMS: ${made.length} files`);
}
process.exit(failed ? 1 : 0);
