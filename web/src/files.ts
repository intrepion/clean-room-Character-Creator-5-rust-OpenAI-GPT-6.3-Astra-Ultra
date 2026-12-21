import { Document } from './bindings/studio';
import { button, el, status } from './dom';
import { bindSync } from './sync';
import { Library } from './library';

const projects = el<HTMLDialogElement>('projects');
const library = el<HTMLDialogElement>('library');
const input = el<HTMLInputElement>('rename');
const file = el<HTMLInputElement>('file');
export const store = new Library();

function download(name: string, bytes: Uint8Array, type: string) {
  const url = URL.createObjectURL(new Blob([new Uint8Array(bytes)], { type }));
  const link = document.createElement('a');
  link.href = url;
  link.download = name.replace(/[\\/:*?"<>|]/g, '_');
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 60000);
}
function entry(parent: string, title: string, onclick: () => void, selected = false) {
  const row = document.createElement('button');
  row.textContent = title;
  row.onclick = onclick;
  row.disabled = selected;
  el(parent).append(row);
}
export function bindFiles(
  current: () => Document,
  change: (op: () => void) => void,
  replace: (doc: Document) => void,
) {
  document
    .querySelectorAll<HTMLButtonElement>('[data-close]')
    .forEach((b) => (b.onclick = () => b.closest('dialog')?.close()));
  bindSync(current, store, replace);
  button('save').onclick = () => {
    try {
      download(current().name() + '.sitterlight', current().encode(), 'application/octet-stream');
    } catch (e) {
      status('Download failed. ' + e, true);
    }
  };
  button('rigged').onclick = () => {
    try {
      download(current().name() + '-rig.glb', current().rigged(), 'model/gltf-binary');
      projects.close();
    } catch (e) {
      el('name-error').textContent = 'Rigged export failed. ' + e;
    }
  };
  button('export').onclick = () => {
    try {
      download(current().name() + '.glb', current().export(), 'model/gltf-binary');
    } catch (e) {
      status('Export failed. ' + e, true);
    }
  };
  button('files').onclick = () => {
    const doc = current();
    input.value = doc.name();
    el('name-error').textContent = '';
    el('variations').replaceChildren();
    doc.variations().forEach((name, i) =>
      entry(
        'variations',
        name,
        () => {
          change(() => doc.select(i));
          projects.close();
        },
        doc.active() === i,
      ),
    );
    projects.showModal();
    input.select();
  };
  const nameChange = (fork: boolean) =>
    change(() => {
      try {
        if (fork) current().fork(input.value);
        else current().rename(input.value);
        projects.close();
      } catch (e) {
        el('name-error').textContent = String(e);
        throw e;
      }
    });
  button('apply-name').onclick = () => nameChange(false);
  button('create').onclick = () => nameChange(true);
  input.onkeydown = (e) => {
    if (e.key === 'Enter') nameChange(false);
  };
  button('new').onclick = async () => {
    try {
      const fresh = new Document();
      await store.switchTo(fresh);
      replace(fresh);
      projects.close();
    } catch (e) {
      el('name-error').textContent = String(e);
    }
  };
  button('help').onclick = () => el<HTMLDialogElement>('instructions').showModal();
  const error = (e: unknown) => {
    el('open-error').textContent = 'Could not open project. ' + String(e);
  };
  async function openCopy(bytes: Uint8Array) {
    try {
      const next = Document.decode(bytes);
      await store.switchTo(next);
      replace(next);
      library.close();
    } catch (e) {
      error(e);
    }
  }
  const damaged = el('damaged');
  function offerRecovery(name: string, ...copies: (Uint8Array | undefined)[]) {
    for (const bytes of copies) {
      if (!bytes) continue;
      try {
        Document.decode(bytes).free();
      } catch {
        continue;
      }
      entry('damaged', 'Recover ' + name + ' as a copy', () => openCopy(bytes));
      damaged.querySelector('button')?.focus();
      return;
    }
  }
  button('open').onclick = async () => {
    damaged.replaceChildren();
    el('confirm').hidden = true;
    el('open-error').textContent = '';
    el('recent').replaceChildren();
    el('recover').hidden = true;
    const original = store.original;
    button('original').hidden = !original;
    button('original').onclick = original
      ? () => download(current().name() + '-original.sitterlight', original, 'application/octet-stream')
      : null;
    library.showModal();
    try {
      const list = await store.list();
      for (const slot of list) {
        entry(
          'recent',
          slot.name + ' • ' + new Date(slot.stamp).toLocaleString(),
          async () => {
            try {
              damaged.replaceChildren();
              const saved = await store.read(slot.id);
              let next: Document;
              try {
                next = Document.decode(saved.bytes);
              } catch (e) {
                error(e);
                offerRecovery(saved.name, saved.previous, saved.original);
                return;
              }
              await store.switchTo(next, saved);
              replace(next);
              library.close();
            } catch (e) {
              error(e);
            }
          },
          slot.id === store.id,
        );
      }
      if (store.id) {
        const saved = await store.read(store.id);
        if (saved.previous) {
          const bytes = saved.previous;
          button('recover').hidden = false;
          button('recover').onclick = () => openCopy(bytes);
        }
      }
    } catch (e) {
      error(e);
    }
  };
  button('choose').onclick = () => file.click();
  file.onchange = async () => {
    damaged.replaceChildren();
    const source = file.files?.[0];
    if (!source) return;
    el('confirm').hidden = true;
    el('open-error').textContent = '';
    file.value = '';
    try {
      if (source.size > Document.limit()) throw Error('File exceeds the project size limit.');
      const bytes = new Uint8Array(await source.arrayBuffer());
      const imported = Document.decode(bytes);
      el('pending').textContent = 'Import ' + imported.name() + '?';
      imported.free();
      el('confirm').hidden = false;
      button('separate').onclick = () => openCopy(bytes);
    } catch (e) {
      error(e);
    }
  };
}
