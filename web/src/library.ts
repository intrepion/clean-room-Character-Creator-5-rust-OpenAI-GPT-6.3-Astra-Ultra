// Local project bytes are deliberately separate from service-worker caches.
import { Document } from './bindings/studio';
import { status } from './dom';

type Slot = { id: string; name: string; stamp: number; revision: string };
type Save = Slot & { bytes: Uint8Array; previous?: Uint8Array; original?: Uint8Array };

function identical(a: Uint8Array, b: Uint8Array) {
  return a.length === b.length && a.every((v, i) => v === b[i]);
}
const DB = 'Sitterlight:' + import.meta.env.BASE_URL;
const open = () =>
  new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open(DB, 1);
    req.onupgradeneeded = () => {
      req.result.createObjectStore('saves');
      req.result.createObjectStore('index');
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
function result<T>(req: IDBRequest<T>) {
  return new Promise<T>((resolve, reject) => {
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

export class Library {
  private db?: IDBDatabase;
  private current?: Slot;
  private archive?: Uint8Array;
  private queue = Promise.resolve();
  private pending = 0;
  private failed = false;
  private ticket = 0;
  get original() {
    return this.archive;
  }
  private attach(doc: Document, slot?: Save) {
    // Loaded bytes may change when the engine upgrades the document. Preserve
    // the original independently of the rolling one-edit recovery snapshot.
    this.archive = slot?.original ?? (slot && !identical(doc.encode(), slot.bytes) ? slot.bytes : undefined);
    this.current = slot;
  }
  get unsaved() {
    return this.failed || this.pending > 0;
  }
  get id() {
    return this.current?.id;
  }
  constructor() {
    window.addEventListener('beforeunload', (e) => {
      if (this.unsaved) {
        e.preventDefault();
        e.returnValue = true;
      }
    });
  }
  async list(): Promise<Slot[]> {
    if (!this.db) return [];
    await this.queue;
    const rows: Slot[] = await result(this.db.transaction('index').objectStore('index').getAll());
    return rows.sort((a, b) => b.stamp - a.stamp);
  }
  async read(id: string): Promise<Save> {
    if (!this.db) throw Error('Browser storage unavailable');
    const copy = await result(this.db.transaction('saves').objectStore('saves').get(id));
    if (!copy) throw Error('Project no longer available');
    return copy;
  }
  async resume() {
    this.db = await open();
    const id = await result(this.db.transaction('saves').objectStore('saves').get('active'));
    if (!id) return new Document();
    const recent = await this.read(id);
    try {
      const restored = Document.decode(recent.bytes);
      this.attach(restored, recent);
      return restored;
    } catch (e) {
      if (!recent.previous) throw e;
      const previous = Document.decode(recent.previous);
      this.save(previous);
      alert('The latest project could not be read. Recovered a separate copy of the previous save.');
      return previous;
    }
  }
  async switchTo(doc: Document, slot?: Save) {
    await this.queue;
    if (this.unsaved) throw Error('Unsaved edits. Download a project copy before leaving.');
    this.attach(doc, slot);
    this.enqueue(doc, slot?.bytes);
  }
  save(doc: Document) {
    this.enqueue(doc);
  }
  private enqueue(doc: Document, existing?: Uint8Array) {
    this.failed = true;
    const bytes = existing ?? doc.encode();
    const original = this.archive;
    const name = doc.name();
    const ticket = ++this.ticket;
    this.pending++;
    status('Saving…');
    this.queue = this.queue
      .then(async () => {
        if (!this.db) throw Error('Local storage unavailable');
        const tx = this.db.transaction(['saves', 'index'], 'readwrite');
        const saves = tx.objectStore('saves');
        const previous = this.current;
        let next: Slot;
        let conflict = false;
        await new Promise<void>((resolve, reject) => {
          const req = saves.get(previous?.id ?? '');
          req.onsuccess = () => {
            const old: Save | undefined = req.result;
            conflict = !!previous && old?.revision !== previous.revision;
            // Reopening an unchanged project only moves the active pointer.
            // Rewriting its bytes would discard the previous recovery point.
            if (old && !conflict && identical(bytes, old.bytes)) {
              next = old;
              saves.put(old.id, 'active');
              return;
            }
            const id = previous && !conflict ? previous.id : crypto.randomUUID();
            next = { id, name, stamp: Date.now(), revision: crypto.randomUUID() };
            const backup = old && !conflict ? old.bytes : undefined;
            saves.put({ ...next, bytes, previous: backup, original }, id);
            saves.put(id, 'active');
            tx.objectStore('index').put(next, id);
          };
          tx.oncomplete = () => resolve();
          tx.onabort = () => reject(tx.error ?? Error('Browser storage failed'));
        });
        this.current = next!;
        if (ticket === this.ticket) {
          this.failed = false;
          status('Saved locally');
        }
        if (conflict)
          alert(
            'A newer version exists in another tab. Both copies were kept. Open projects to choose either version.',
          );
      })
      .catch((e) => {
        if (ticket === this.ticket) {
          this.failed = true;
          status('Not saved. Use Save to download.', true);
        }
        console.warn(String(e));
      })
      .finally(() => {
        this.pending--;
      });
  }
}
