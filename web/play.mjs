import { Terminal } from './xterm.mjs';
import init, { WebPong } from './pong.js';

const mount = document.querySelector('#terminal');
const status = document.querySelector('#status');
const play = document.querySelector('#play');

async function start() {
  await init();
  const game = new WebPong();
  const cols = WebPong.cols();
  const rows = WebPong.rows();
  const stepMs = WebPong.tick_ms();
  const fontFamily = 'monospace';
  const terminal = new Terminal({ cols, rows, fontFamily, fontSize: 16, lineHeight: 1.1,
    scrollback: 0, theme: { background: '#09120d', foreground: '#b5f68d' } });
  terminal.open(mount);
  terminal.textarea.setAttribute('aria-label', 'Pong controls: W and S, up and down, Enter to serve, Escape to exit');
  document.querySelector('#grid-size').textContent = `${cols} × ${rows}`;

  const measure = document.createElement('canvas').getContext('2d');
  const resize = () => {
    const area = mount.parentElement;
    const inset = parseFloat(getComputedStyle(area).paddingInlineStart) + parseFloat(getComputedStyle(area).paddingInlineEnd);
    const width = area.clientWidth - inset;
    for (let size = 16; size >= 11; size--) {
      measure.font = `${size}px ${fontFamily}`;
      if (Math.ceil(measure.measureText('X').width) * cols <= width || size === 11) {
        if (terminal.options.fontSize !== size) terminal.options.fontSize = size;
        break;
      }
    }
  };
  new ResizeObserver(resize).observe(mount.parentElement);
  resize();

  const moves = new Map([['w', [1, -1]], ['s', [1, 1]], ['arrowup', [2, -1]], ['arrowdown', [2, 1]]]);
  const held = new Map();
  let phase = game.status();
  let nextTick = 0;
  const focused = () => !document.hidden && document.hasFocus() && document.activeElement === terminal.textarea;
  function draw() {
    phase = game.status();
    const label = phase === 'Rally in progress' && !focused() ? 'Paused. Focus the court to resume.' : phase;
    if (status.textContent !== label) status.textContent = label;
    const button = phase === 'Rally in progress' ? 'Focus court' : phase.endsWith('wins') ? 'Play again' : 'Play';
    if (play.textContent !== button) play.textContent = button;
    terminal.write('\x1b[?25l\x1b[H\x1b[2J' + game.frame());
  }

  function serve() {
    if (phase !== 'Rally in progress') {
      held.clear();
      game.serve();
      nextTick = performance.now() + stepMs;
    }
    terminal.focus();
    draw();
  }

  function focusChanged() {
    held.clear();
    nextTick = performance.now() + stepMs;
    draw();
  }

  play.addEventListener('click', serve);
  terminal.textarea.addEventListener('focus', focusChanged);
  terminal.textarea.addEventListener('blur', focusChanged);
  window.addEventListener('blur', focusChanged);
  window.addEventListener('focus', focusChanged);
  document.addEventListener('visibilitychange', focusChanged);
  terminal.attachCustomKeyEventHandler((event) => {
    const key = event.key.toLowerCase();
    if (event.ctrlKey || event.metaKey || event.altKey || key === 'tab') return true;
    event.preventDefault();
    if (event.type === 'keyup') held.delete(key);
    if (event.type !== 'keydown' || event.repeat) return false;
    if (key === 'enter') serve();
    else if (key === 'escape' || key === 'q') {
      game.reset();
      play.focus();
      draw();
    } else if (moves.has(key) && phase === 'Rally in progress') {
      held.set(key, performance.now() + 175);
      game.move_paddle(...moves.get(key));
      draw();
    }
    return false;
  });

  function frame(now) {
    if (focused() && phase === 'Rally in progress') {
      let changed = false;
      for (const [key, due] of held) {
        if (now < due) continue;
        game.move_paddle(...moves.get(key));
        held.set(key, now + 60);
        changed = true;
      }
      if (now >= nextTick) {
        game.tick();
        nextTick = now + stepMs;
        changed = true;
      }
      if (changed) draw();
    }
    requestAnimationFrame(frame);
  }

  play.disabled = false;
  draw();
  requestAnimationFrame(frame);
}

start().catch((error) => {
  status.textContent = 'Pong could not load. Try refreshing in a browser with WebAssembly support.';
  console.error(error);
});
