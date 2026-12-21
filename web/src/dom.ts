export const el = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(id) as T;
export const button = (id: string) => el<HTMLButtonElement>(id);
export const press = (btn: HTMLButtonElement, on: boolean) => btn.setAttribute('aria-pressed', String(on));
export const pressed = (id: string) => button(id).getAttribute('aria-pressed') === 'true';
export const toggle = (id: string) => {
  press(button(id), !pressed(id));
  return pressed(id);
};
export function status(message: string, error = false) {
  el('status').textContent = message;
  el('status').parentElement?.classList.toggle('error', error);
}
