import { bindFiles, store } from './files';
import init, { Document, Viewport } from './bindings/studio';

import { button, el, press, pressed, toggle, status } from './dom';
const search = el<HTMLInputElement>('search');
const names: Record<string, string[]> = {
  iris: ['Hazel', 'Ocean', 'Jade', 'Umber', 'Slate', 'Amber'],
  hair_color: ['Espresso', 'Chestnut', 'Honey', 'Copper', 'Ash', 'Silver'],
  outfit: ['Teal', 'Clay', 'Midnight', 'Linen', 'Wine', 'Moss'],
  hair: ['Swept', 'Crop', 'Shaved', 'Bob', 'Coils'],
  garment: ['Rib', 'Crew', 'Jacket'],
};

import { gestures, shortcuts, type Control } from './gestures';
const section: Record<string, string> = {
  head: 'Structure',
  nose: 'Nose & mouth',
  asymmetry: 'Balance',
  height: 'Proportions',
  legs: 'Limbs & neck',
  spacing: 'Shape',
  iris: 'Color',
  age: 'Complexion',
  hair_color: 'Color',
  hair: 'Style',
  outfit: 'Fabric',
};
let doc: Document;
let controls: Control[];
let group = 'Face';
let scene: Viewport | undefined;
let comparison: Document | undefined;
function endCompare() {
  if (!comparison) return;
  press(button('compare'), false);
  comparison.free();
  comparison = undefined;
  el('view-label').hidden = true;
}
function compare() {
  if (comparison) endCompare();
  else {
    comparison = doc.comparison();
    press(button('compare'), true);
    el('view-label').textContent =
      doc.variations().length === 1 ? 'Original shape' : 'Comparing · ' + comparison.name();
    el('view-label').hidden = false;
  }
  redraw();
}
function pick(id: string) {
  const c = controls.find((c) => c.id === id);
  if (!c) return;
  selectGroup(c.group);
  const row = el('field-' + id);
  row.classList.add('selected');
  row.scrollIntoView({ block: 'nearest' });
  return c;
}
let canvas = el<HTMLCanvasElement>('model');
function size() {
  const dpr = Math.min(devicePixelRatio, 2, 4096 / Math.max(canvas.clientWidth, canvas.clientHeight));
  const width = Math.max(1, Math.round(canvas.clientWidth * dpr));
  if (width !== canvas.width) canvas.width = width;
  const height = Math.max(1, Math.round(canvas.clientHeight * dpr));
  if (height !== canvas.height) canvas.height = height;
}
async function show() {
  for (const gl of [false, true]) {
    try {
      if (gl) {
        const fallback = canvas.cloneNode() as HTMLCanvasElement;
        canvas.replaceWith(fallback);
        canvas = fallback;
      }
      size();
      scene = await Viewport.open(canvas, gl);
      scene.render(doc);
      gestures(canvas, scene, () => doc, redraw, pick, preview, edit, refresh);
      el('loading').hidden = true;
      el('backend').textContent = gl ? 'WebGL2' : 'WebGPU';
      new ResizeObserver(() => {
        size();
        scene?.resize(canvas.width, canvas.height);
        scene?.render(comparison ?? doc);
      }).observe(canvas);
      return;
    } catch (error) {
      console.warn(String(error));
      scene = undefined;
    }
  }
  el('loading').textContent = 'Graphics unavailable. You can still edit and save.';
  el('backend').textContent = 'No graphics';
}

let pendingFrame = 0;
function redraw(id?: string, value?: number) {
  cancelAnimationFrame(pendingFrame);
  pendingFrame = requestAnimationFrame(() => {
    try {
      if (id && value !== undefined) scene?.preview(doc, id, value);
      else scene?.render(comparison ?? doc);
    } catch (error) {
      status(String(error), true);
    }
  });
}
function syncField(input: HTMLInputElement, c: Control, value: number) {
  input.value = String(value);
  input.style.setProperty('--mark', (100 * (value - c.min)) / (c.max - c.min) + '%');
  input.style.setProperty('--base', (100 * (c.default - c.min)) / (c.max - c.min) + '%');
}
function buildRow(c: Control) {
  const row = document.createElement('div');
  row.className = 'field';
  row.id = 'field-' + c.id;
  const label = document.createElement('label');
  label.textContent = c.label;
  label.htmlFor = c.id;
  row.append(label);
  if (c.id in names) {
    const choices = document.createElement('div');
    choices.className = 'choices';
    names[c.id].forEach((name, index) => {
      const choice = document.createElement('button');
      choice.title = name;
      choice.setAttribute('aria-label', name);
      choice.dataset.value = String(index);
      if (c.id === 'hair' || c.id === 'garment') choice.textContent = name;
      else choice.style.backgroundColor = 'rgb(' + doc.swatch(c.id, index).join(',') + ')';
      choice.onclick = () => edit(c, index);
      choices.append(choice);
    });
    label.removeAttribute('for');
    row.append(choices);
    return row;
  }
  const range = document.createElement('input');
  const box = document.createElement('input');
  box.type = 'number';
  box.setAttribute('aria-label', c.label + ' value');
  range.type = 'range';
  range.id = c.id;
  for (const input of [range, box]) {
    input.min = String(c.min);
    input.max = String(c.max);
    syncField(input, c, doc.value(c.id));
  }
  range.oninput = () => preview(c, range.valueAsNumber);
  range.onchange = () => edit(c, range.valueAsNumber);
  range.ondblclick = () => edit(c, c.default);
  box.onchange = () => {
    if (box.value !== '' && box.validity.valid) edit(c, box.valueAsNumber);
    else {
      box.reportValidity();
      refresh();
    }
  };
  box.onkeydown = (e) => {
    if (e.key === 'Enter') box.blur();
    if (e.key === 'Escape') {
      box.value = String(doc.value(c.id));
      box.blur();
    }
  };
  row.append(box, range);
  return row;
}

function sync(c: Control, value: number) {
  const row = el('field-' + c.id);
  if (!row) return;
  row.classList.toggle('modified', value !== c.default);
  row.querySelectorAll('input').forEach((i) => syncField(i, c, value));
  row.querySelectorAll('button').forEach((b) => press(b, Number(b.dataset.value) === value));
}
function preview(c: Control, value: number) {
  endCompare();
  sync(c, value);
  redraw(c.id, value);
}
function edit(c: Control, value: number) {
  update(() => doc.edit(c.id, value));
}
function update(operation: () => unknown) {
  try {
    endCompare();
    operation();
    store.save(doc);
    if (pressed('changed')) inspector();
    else refresh();
    redraw();
  } catch (e) {
    status(String(e), true);
    refresh();
  }
}
function refresh() {
  el('name').textContent = doc.name();
  button('undo').disabled = !doc.can_undo();
  button('redo').disabled = !doc.can_redo();
  for (const c of controls) sync(c, doc.value(c.id));
}
function inspector() {
  const list = el('controls');
  list.replaceChildren();
  const query = search.value.trim().toLowerCase();
  const modified = pressed('changed');
  const filtering = !!query || modified;
  el('title').textContent = query ? 'Search' : modified ? 'Modified' : group;
  button('reset').hidden = filtering;
  document
    .querySelectorAll<HTMLButtonElement>('[data-group]')
    .forEach((b) => press(b, !filtering && b.dataset.group === group));
  let last = '';
  for (const c of controls) {
    if (filtering) {
      if (![c.label, c.group].join(' ').toLowerCase().includes(query)) continue;
      if (modified && doc.value(c.id) === c.default) continue;
    } else if (c.group !== group) continue;
    if (filtering ? last !== c.group : c.id in section) {
      const h = document.createElement('h2');
      h.textContent = filtering ? c.group : section[c.id];
      list.append(h);
    }
    list.append(buildRow(c));
    last = c.group;
  }
  if (!last) list.textContent = query ? 'No matching controls.' : 'No modified controls.';
  refresh();
}
function selectGroup(name: string) {
  group = name;
  search.value = '';
  press(button('changed'), false);
  inspector();
  el('controls').scrollTop = 0;
}
async function start() {
  await init();
  try {
    doc = await store.resume();
    status(store.id ? 'Saved locally' : 'Ready');
  } catch (e) {
    doc = new Document();
    status('Could not restore project. Use Open to recover.', true);
    console.warn(String(e));
  }
  bindFiles(
    () => doc,
    update,
    (next) => {
      endCompare();
      doc.free();
      doc = next;
      selectGroup('Face');
      redraw();
    },
  );
  controls = JSON.parse(doc.controls());
  inspector();
  document.querySelectorAll<HTMLButtonElement>('[data-group]').forEach(
    (b) =>
      (b.onclick = () => {
        selectGroup(b.dataset.group!);
        button(['Body', 'Clothing'].includes(group) ? 'full' : 'portrait').click();
      }),
  );
  button('compare').onclick = compare;
  shortcuts();
  button('undo').onclick = () => update(() => doc.undo());
  button('redo').onclick = () => update(() => doc.redo());
  button('reset').onclick = () => update(() => doc.reset(group));
  button('changed').onclick = () => {
    toggle('changed');
    inspector();
  };
  search.oninput = inspector;
  document.querySelector('header')!.inert = false;
  if ('serviceWorker' in navigator)
    navigator.serviceWorker
      .register(import.meta.env.BASE_URL + 'sw.js', { scope: import.meta.env.BASE_URL })
      .then(() => navigator.serviceWorker.ready)
      .then(() => (el('offline').textContent = 'Ready to open offline.'))
      .catch(() => (el('offline').textContent = 'Offline caching unavailable. Download a project copy.'));
  await show();
}
start().catch((e) => {
  el('loading').textContent = 'Studio failed to load. ' + String(e);
});
