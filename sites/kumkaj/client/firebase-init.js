// Firebase web app for kumkaj.com — Auth for site chrome.
// Bundled into static/js/firebase-init.js.
// Modes (never mixed — client/site-env.js, rule in sites/_shared/client/dev-mode.js):
//   Production (the real domain) → real Auth.
//   Local / private LAN page → Auth Emulator on the same host.
import { AUTH_EMULATOR } from "./site-env.js";
import { initializeApp } from "firebase/app";
import {
  connectAuthEmulator,
  getAuth,
  onAuthStateChanged,
  GoogleAuthProvider,
  signInWithPopup,
  signInWithEmailAndPassword,
  createUserWithEmailAndPassword,
} from "firebase/auth";

const firebaseConfig = {
  apiKey: "AIzaSyCNJi5AM2EbjdKDeg3afxDIaufGuz5dks8",
  authDomain: "kumkaj.com",
  projectId: "kumkaj-b32abc",
  storageBucket: "kumkaj-b32abc.firebasestorage.app",
  messagingSenderId: "707475164705",
  appId: "1:707475164705:web:66e19a525b1d568ab91d60",
};

const app = initializeApp(firebaseConfig);
const auth = getAuth(app);

if (AUTH_EMULATOR) {
  connectAuthEmulator(auth, AUTH_EMULATOR, { disableWarnings: true });
}

function chipLabel(user) {
  if (!user) return "";
  const name = String(user.displayName || "").trim();
  if (name) {
    const parts = name.split(/\s+/).filter(Boolean);
    if (parts.length >= 2) {
      return (parts[0].charAt(0) + parts[1].charAt(0)).toUpperCase();
    }
    return name.slice(0, 2).toUpperCase();
  }
  const email = String(user.email || "").trim();
  if (email) return email.slice(0, 2).toUpperCase();
  const phone = String(user.phoneNumber || "").replace(/\D/g, "");
  if (phone.length >= 2) return phone.slice(-2);
  return "Account";
}

/** Keep `#auth=XX` in the hash so Makepad wasm can show the Login chip (no web-sys).
 * The address is rewritten in place: a sign-in adds no history entry. (After
 * the page's load, `location.hash =` adds one — on `/account?checkout=…` the
 * entry below would still ask for that checkout, and Back + reload would pay
 * it again; and a sign-in's "back to where you came from" would only undo
 * the hash.) replaceState fires no hashchange, so it is fired by hand for
 * Makepad, as lang-nav.js does. */
function syncAuthHash(label) {
  // The Makepad home ("/") is the only page that reads #auth=; other pages keep their URL.
  if (typeof location === "undefined" || location.pathname !== "/") return;
  const raw = String(location.hash || "").replace(/^#/, "");
  const parts = raw
    .split("&")
    .map((p) => p.trim())
    .filter((p) => p && !/^auth=/i.test(p));
  if (label) {
    parts.push("auth=" + encodeURIComponent(label));
  }
  const nextBody = parts.join("&");
  const next = nextBody ? "#" + nextBody : "";
  if ((location.hash || "") === next) return;
  try {
    if (nextBody) {
      history.replaceState(history.state, "", location.pathname + location.search + next);
    } else {
      history.replaceState(null, "", location.pathname + location.search);
    }
    try {
      window.dispatchEvent(new HashChangeEvent("hashchange"));
    } catch (__) {
      try {
        window.dispatchEvent(new Event("hashchange"));
      } catch (___) {}
    }
  } catch (_) {}
}

function publishAuthChip(user) {
  const label = user ? chipLabel(user) : "";
  try {
    if (user) {
      localStorage.setItem(
        "kumkaj.auth.chip",
        JSON.stringify({
          label,
          uid: user.uid,
        })
      );
    } else {
      localStorage.removeItem("kumkaj.auth.chip");
    }
  } catch (_) {}
  syncAuthHash(label);
  try {
    window.dispatchEvent(
      new CustomEvent("kumkaj:auth", { detail: { signedIn: !!user } })
    );
  } catch (_) {}
}

// Re-attach auth= after other hash bridges (#lang / #authmenu) clear themselves.
if (typeof window !== "undefined") {
  window.addEventListener("hashchange", () => {
    try {
      const hash = location.hash || "";
      // Let lang / auth-menu handlers run first; do not fight them mid-open.
      if (/(?:^|[&#])lang(?:&|$)/.test(hash) || /(?:^|[&#])authmenu(?:&|$)/.test(hash)) {
        return;
      }
      const raw = localStorage.getItem("kumkaj.auth.chip");
      if (!raw) return;
      const parsed = JSON.parse(raw);
      const label = parsed && parsed.label ? String(parsed.label) : "";
      if (!label) return;
      if (!/auth=/i.test(hash)) {
        syncAuthHash(label);
      }
    } catch (_) {}
  });
}

if (typeof window !== "undefined") {
  window.__SITE_AUTH__ = auth;
  window.__SITE_APP__ = app;
  window.__SITE_PRODUCT_NAME__ = window.__SITE_PRODUCT_NAME__ || "Kumkaj";
  window.__SITE_ACCOUNT_HREF__ = window.__SITE_ACCOUNT_HREF__ || "/account";
  window.__SITE_API_BASE__ = window.__SITE_API_BASE__ || "";
  window.__SITE_SIGN_IN_GOOGLE__ = () =>
    signInWithPopup(auth, new GoogleAuthProvider());
  window.__SITE_SIGN_IN_EMAIL__ = (email, password) =>
    signInWithEmailAndPassword(auth, email, password);
  window.__SITE_REGISTER_EMAIL__ = (email, password) =>
    createUserWithEmailAndPassword(auth, email, password);
}

// Signed-in chip for the Makepad home: keep #auth=XX in the hash from the
// last session at once, then follow Firebase (sign-in, sign-out, reload).
if (typeof window !== "undefined") {
  try {
    const raw = localStorage.getItem("kumkaj.auth.chip");
    if (raw) {
      const parsed = JSON.parse(raw);
      if (parsed && parsed.label) syncAuthHash(String(parsed.label));
    }
  } catch (_) {}
  onAuthStateChanged(
    auth,
    (user) => publishAuthChip(user),
    () => publishAuthChip(null)
  );
  window.addEventListener("pageshow", (ev) => {
    if (ev.persisted) publishAuthChip(auth.currentUser || null);
  });
}

export { app, auth };
