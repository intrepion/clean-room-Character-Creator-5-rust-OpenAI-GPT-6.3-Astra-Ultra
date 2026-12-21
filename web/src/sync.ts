// Manual snapshot exchange. The editor never contacts a server on startup or on local edits.
import { Document } from './bindings/studio';
import { button, el } from './dom';
import type { Library } from './library';

const encode = (text: string) => new TextEncoder().encode(text);
async function digest(parts: unknown[]) {
  const bytes = await crypto.subtle.digest('SHA-256', encode(JSON.stringify(parts)));
  return Array.from(new Uint8Array(bytes), (x) => x.toString(16).padStart(2, '0')).join('');
}
function revision(value: unknown) {
  if (typeof value !== 'number' || !Number.isInteger(value) || value < 1 || value > 0xffffffff)
    throw Error('Invalid server revision.');
  return value;
}

type Reply = { code?: string; revision?: number; document?: string; items?: { revision: number }[] };
async function readReply(response: Response): Promise<Reply> {
  if (!response.body) throw Error('Missing response.');
  const reader = response.body.getReader();
  const decoder = new TextDecoder('utf-8', { fatal: true });
  let count = 0,
    json = '';
  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    count += value.byteLength;
    if (count > 4 * 1024 * 1024) {
      await reader.cancel();
      throw Error('Sync response too large.');
    }
    json += decoder.decode(value, { stream: true });
  }
  return JSON.parse(json + decoder.decode());
}

export function bindSync(current: () => Document, store: Library, replace: (doc: Document) => void) {
  const dialog = el<HTMLDialogElement>('vault');
  const secret = el<HTMLInputElement>('token');
  const log = el('sync-status');
  const history = el('revisions');
  let waiting = false;
  button('sync').onclick = () => {
    el<HTMLDialogElement>('projects').close();
    log.textContent = '';
    history.replaceChildren();
    dialog.showModal();
  };
  dialog.oncancel = (e) => {
    if (waiting) e.preventDefault();
  };
  dialog.onclose = () => {
    secret.value = '';
  };
  dialog.oninput = (event) => {
    if (event.target === el('endpoint')) secret.value = '';

    log.textContent = '';
    history.replaceChildren();
  };

  async function run(action: 'Publish' | 'History' | 'Read', cursor = 0) {
    if (waiting) return;
    waiting = true;
    const disable = (state: boolean) =>
      dialog
        .querySelectorAll<HTMLButtonElement | HTMLInputElement>('button,input')
        .forEach((b) => (b.disabled = state));
    disable(true);
    history.replaceChildren();
    log.classList.remove('error');
    log.textContent = 'Connecting…';
    try {
      const endpoint = new URL(el<HTMLInputElement>('endpoint').value.trim());
      const local = ['localhost', '127.0.0.1', '[::1]'].includes(endpoint.hostname);
      if (
        (endpoint.protocol !== 'https:' && !(local && endpoint.protocol === 'http:')) ||
        endpoint.href !== endpoint.origin + '/'
      )
        throw Error('Use an HTTPS origin or loopback HTTP address without a path.');
      const projectId = el<HTMLInputElement>('remote-id').value.trim();
      if (!/^[a-zA-Z0-9_-]{1,64}$/.test(projectId))
        throw Error('Use letters, digits, dashes or underscores for the project ID.');
      const token = secret.value;
      if (!/^[a-fA-F0-9]{64}$/.test(token)) throw Error('Enter the 64-character access token.');
      const binding = async () =>
        'sitterlight-sync.' +
        (await digest([import.meta.env.BASE_URL, endpoint.origin, token, projectId, store.id]));
      let body: object;
      let key = '',
        base = 0;
      if (action === 'Publish') {
        // Re-check for a divergent save made by a second tab before using this copy's base.
        store.save(current());
        await store.list();
        if (!store.id || store.unsaved) throw Error('Save a local copy before publishing.');
        key = await binding();
        const stored = localStorage.getItem(key);
        if (stored !== null) base = revision(Number(stored));
        const document = new TextDecoder().decode(current().encode());
        const requestId = await digest([key, base, document]);
        body = { projectId, expectedRevision: base, requestId, document };
      } else body = action === 'History' ? { projectId, before: cursor } : { projectId, revision: cursor };
      const response = await fetch(endpoint.origin + '/sitterlight.sync.v1.Vault/' + action, {
        method: 'POST',
        cache: 'no-store',
        credentials: 'omit',
        redirect: 'error',
        referrerPolicy: 'no-referrer',
        headers: {
          'Content-Type': 'application/json',
          'Connect-Protocol-Version': '1',
          Authorization: 'Bearer ' + token,
        },
        body: JSON.stringify(body),
        signal: AbortSignal.timeout(14000),
      }).catch(() => {
        throw Error('Server unreachable. Retry the same action when connected.');
      });
      const result = await readReply(response);
      if (!response.ok) {
        switch (result.code) {
          case 'aborted':
            throw Error('Revision changed. Open the latest as a copy or publish under another project ID.');
          case 'permission_denied':
          case 'unauthenticated':
            throw Error('Check the access token.');
          case 'not_found':
            throw Error('No such project or revision.');
          case 'resource_exhausted':
            throw Error('Server limit reached. Retry in one minute.');
          default:
            throw Error('Server rejected the request.');
        }
      }
      if (action === 'History') {
        const items = result.items ?? [];
        if (!Array.isArray(items) || items.length > 50) throw Error('Invalid history.');
        const revisions = items.map((i) => revision(i.revision));
        log.textContent = items.length ? 'Choose a revision to restore.' : 'No revisions found.';
        const add = (label: string, callback: () => void) => {
          const b = document.createElement('button');
          b.textContent = label;
          b.onclick = callback;
          history.append(b);
        };
        for (const n of revisions) add('Open revision ' + n + ' as copy', () => run('Read', n));
        if (revisions.length === 50) add('Older revisions', () => run('History', revisions[49]));
      } else if (action === 'Publish') {
        if (revision(result.revision) !== base + 1) throw Error('Unexpected server revision.');
        localStorage.setItem(key, String(result.revision));
        log.textContent = 'Published revision ' + result.revision + '.';
      } else {
        const n = revision(result.revision);
        if ((cursor !== 0 && cursor !== n) || typeof result.document !== 'string')
          throw Error('Invalid server copy.');
        const next = Document.decode(encode(result.document));
        try {
          await store.switchTo(next);
        } catch (e) {
          next.free();
          throw e;
        }
        replace(next);
        await store.list();
        if (store.unsaved || !store.id)
          throw Error('Could not save the downloaded copy locally. Use Save to keep a file.');
        localStorage.setItem(await binding(), String(n));
        dialog.close();
      }
    } catch (e) {
      log.classList.add('error');
      log.textContent = e instanceof Error ? e.message : String(e);
    } finally {
      disable(false);
      waiting = false;
    }
  }
  button('publish').onclick = () => run('Publish');
  button('pull').onclick = () => run('Read');
  button('history').onclick = () => run('History');
}
