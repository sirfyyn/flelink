// Tells the person when something they waited for is done while FLE Link is not in front: a model is ready, a download
// finished or failed, a long answer is written, a tool waits for their OK. FLE Link itself shows the system notification
// (/api/notify), so the browser asks for no permission and the app needs no plugin. Nothing is shown while the page is
// in front, and the setting "Notify me" turns it off.
import { post } from "./api.js";
import { tr } from "./i18n.js";

let lastAt = 0;

const away = () => document.hidden || !document.hasFocus();

export function notifyEnabled(store) {
  return store?.state?.settings?.notify !== false;
}

// title and body are English; they go out in the chosen language
export function notifyAway(store, title, body = "") {
  if (!away() || !notifyEnabled(store)) return;
  const now = Date.now();
  if (now - lastAt < 1500) return; // two events in one poll: the first is enough
  lastAt = now;
  post("/api/notify", { title: tr(title), body: tr(body) }).catch(() => { /* an older FLE Link, or none of the tools */ });
}
