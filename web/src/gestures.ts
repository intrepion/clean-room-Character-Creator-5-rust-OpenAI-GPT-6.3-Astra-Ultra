import type { Document, Viewport } from './bindings/studio';
import { button, el, press, pressed, toggle } from './dom';
export type Control = { id: string; label: string; group: string; min: number; max: number; default: number };
export function gestures(
  canvas: HTMLCanvasElement,
  scene: Viewport,
  current: () => Document,
  redraw: () => void,
  select: (id: string) => Control | undefined,
  preview: (c: Control, value: number) => void,
  commit: (c: Control, value: number) => void,
  cancel: () => void,
) {
  const label = el('view-label');
  const frame = (body: boolean) => {
    scene.frame(body, canvas.width / canvas.height);
    press(button('portrait'), !body);
    press(button('full'), body);
    redraw();
  };
  button('portrait').onclick = () => frame(false);
  button('full').onclick = () => frame(true);
  button('frame').onclick = () => {
    scene.angle(0);
    frame(pressed('full'));
  };
  for (const [id, yaw] of Object.entries({ front: 0, profile: Math.PI / 2, back: Math.PI })) {
    button(id).onclick = () => {
      scene.angle(yaw);
      redraw();
    };
  }
  const light = el<HTMLSelectElement>('light');
  const inspect = () => {
    scene.inspect(pressed('projection'), pressed('clay'), light.selectedIndex);
    redraw();
  };
  button('clay').onclick = () => {
    toggle('clay');
    inspect();
  };
  button('projection').onclick = () => {
    button('projection').querySelector('span')!.textContent = toggle('projection')
      ? 'Orthographic'
      : 'Perspective';
    inspect();
  };
  light.onchange = inspect;
  const pose = el<HTMLSelectElement>('pose');
  pose.onchange = () => {
    const body = scene.pose(pose.selectedIndex, canvas.width / canvas.height);
    press(button('portrait'), !body);
    press(button('full'), body);
    redraw();
  };
  const zoom = (factor: number) => {
    scene.zoom(factor);
    redraw();
  };
  button('in').onclick = () => zoom(1.2);
  button('out').onclick = () => zoom(1 / 1.2);
  canvas.onwheel = (e) => {
    e.preventDefault();
    zoom(Math.exp(-Math.sign(e.deltaY) * 0.09));
  };
  canvas.onkeydown = (e) => {
    const x = Number(e.key === 'ArrowRight') - Number(e.key === 'ArrowLeft');
    const y = Number(e.key === 'ArrowUp') - Number(e.key === 'ArrowDown');
    if (!x && !y) return;
    e.preventDefault();
    if (e.shiftKey) scene.pan(x * 0.02, y * 0.02);
    else scene.rotate(-x * 0.12, y * 0.12);
    redraw();
  };
  const touches = new Map<number, PointerEvent>();
  let picking: Control | undefined;
  let initial = 0,
    next = 0,
    offset = 0;
  const distance = () => {
    const [a, b] = [...touches.values()];
    return Math.max(1, Math.hypot(a.clientX - b.clientX, a.clientY - b.clientY));
  };
  function drop() {
    if (picking) {
      picking = undefined;
      label.hidden = true;
      cancel();
      redraw();
    }
  }
  canvas.onpointerdown = (e) => {
    if (e.button > 1) return;
    e.preventDefault();
    canvas.focus({ preventScroll: true });
    canvas.setPointerCapture(e.pointerId);
    touches.set(e.pointerId, e);
    if (touches.size > 1) {
      drop();
      return;
    }
    if (e.altKey || e.button === 1 || pressed('compare')) return;
    const bounds = canvas.getBoundingClientRect();
    const id = scene.pick(
      current(),
      (e.clientX - bounds.x) / bounds.width,
      (e.clientY - bounds.y) / bounds.height,
      bounds.width / bounds.height,
    );
    if (!id) return;
    const c = select(id);
    if (!c || id === 'hair') return;
    picking = c;
    initial = next = current().value(c.id);
    offset = 0;
    label.textContent = c.label + ' · ' + next;
    label.hidden = false;
  };
  canvas.onpointermove = (e) => {
    const old = touches.get(e.pointerId);
    if (!old) return;
    const previousDistance = touches.size > 1 ? distance() : 0;
    touches.set(e.pointerId, e);
    if (previousDistance) {
      zoom(distance() / previousDistance);
      return;
    }
    const dx = e.clientX - old.clientX,
      dy = e.clientY - old.clientY;
    if (picking) {
      offset += (dx - dy) * (e.shiftKey ? 0.2 : 1);
      const c = picking;
      next = Math.round(Math.max(c.min, Math.min(c.max, initial + (offset * (c.max - c.min)) / 220)));
      preview(c, next);
      label.textContent = c.label + ' · ' + next;
      return;
    }
    if (e.buttons === 4) scene.pan((dx * 0.47) / canvas.clientHeight, (dy * 0.27) / canvas.clientHeight);
    else scene.rotate(dx * 0.009, dy * 0.009);
    redraw();
  };
  canvas.onpointerup = (e) => {
    touches.delete(e.pointerId);
    if (picking) {
      if (next !== initial) commit(picking, next);
      drop();
    }
  };
  canvas.onlostpointercapture = canvas.onpointercancel = (e) => {
    touches.delete(e.pointerId);
    drop();
  };
  window.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      touches.clear();
      drop();
    }
  });
}

export function shortcuts() {
  document.addEventListener('keydown', (e) => {
    if (document.querySelector('dialog[open]')) return;
    if (
      (e.target instanceof HTMLInputElement && e.target.type !== 'range') ||
      e.target instanceof HTMLSelectElement
    )
      return;
    const key = e.key.toLowerCase();
    const id =
      e.metaKey || e.ctrlKey
        ? { s: 'save', z: e.shiftKey ? 'redo' : 'undo', y: 'redo' }[key]
        : { f: 'portrait', b: 'full', c: 'compare', '?': 'help', '+': 'in', '=': 'in', '-': 'out' }[key];
    if (!id || e.altKey) return;
    e.preventDefault();
    button(id).click();
  });
}
