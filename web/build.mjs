import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

process.chdir(fileURLToPath(new URL('.', import.meta.url)));
const target = 'wasm32-unknown-unknown';
const dir = '../target/browser';
execFileSync('cargo', ['build', '--manifest-path', '../Cargo.toml', '--locked', '--release', '--lib', '--target', target, '--target-dir', dir], { stdio: 'inherit' });
rmSync('dist', { recursive: true, force: true });
mkdirSync('dist');
execFileSync('wasm-bindgen', [`${dir}/${target}/release/pong_cli_rust.wasm`, '--target', 'web', '--out-dir', 'dist', '--out-name', 'pong', '--no-typescript'], { stdio: 'inherit' });
for (const path of ['index.html', 'play.mjs', 'style.css']) copyFileSync(path, `dist/${path}`);
const xterm = 'node_modules/@xterm/xterm';
copyFileSync(`${xterm}/lib/xterm.mjs`, 'dist/xterm.mjs');
copyFileSync(`${xterm}/css/xterm.css`, 'dist/xterm.css');
copyFileSync(`${xterm}/LICENSE`, 'dist/LICENSE-xterm.txt');
copyFileSync('../LICENSE', 'dist/LICENSE-pong.txt');
