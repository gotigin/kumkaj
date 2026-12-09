/**
 * Auth chrome for HTML topnav and Makepad homes.
 *
 * HTML pages: Login / Account are real <a data-nav="login|account"> items.
 * This script hides them when signed in and shows avatar + Account / Sign out.
 *
 * Makepad homes (no .topnav): when signed in, a fixed float covers the Login
 * chip with the same avatar menu. `#authmenu` (wasm Login click while signed
 * in) opens that menu. Words use `account` / `acct_sign_out` via siteT or English.
 */
(function () {
  "use strict";

  var ACCOUNT =
    (typeof window !== "undefined" && window.__SITE_ACCOUNT_HREF__) || "/account";
  if (ACCOUNT === "#") ACCOUNT = "/account";

  var FLOAT_ID = "site-auth-float";
  var bound = false;
  var docCloserBound = false;

  function tr(key, english) {
    try {
      if (typeof window.siteT === "function") return window.siteT(key, english);
    } catch (_) {}
    return english;
  }

  function el(tag, attrs, kids) {
    var n = document.createElement(tag);
    if (attrs) {
      Object.keys(attrs).forEach(function (k) {
        if (k === "className") n.className = attrs[k];
        else if (k === "text") n.textContent = attrs[k];
        else if (k === "hidden") n.hidden = !!attrs[k];
        else if (k.indexOf("on") === 0 && typeof attrs[k] === "function") {
          n.addEventListener(k.slice(2).toLowerCase(), attrs[k]);
        } else if (attrs[k] != null && attrs[k] !== false) {
          n.setAttribute(k, attrs[k] === true ? "" : String(attrs[k]));
        }
      });
    }
    (kids || []).forEach(function (c) {
      if (c) n.appendChild(c);
    });
    return n;
  }

  function htmlNav() {
    // Prefer .topnav: legal pages wrap it in <header class="topbar">, and
    // querySelector(".topnav, .topbar") would return the outer header first —
    // insertBefore(host, #site-lang-chrome) then throws NotFoundError because
    // the lang slot is a child of .topnav, not of .topbar.
    return document.querySelector(".topnav") || document.querySelector(".topbar");
  }

  function isMakepadShell() {
    return !htmlNav() && !!(document.querySelector("canvas") || document.querySelector(".cx_webgl_textinput"));
  }

  /** Every topnav entry that means "go sign in / open account" while signed out. */
  function authEntryLinks() {
    var n = htmlNav();
    if (!n) return [];
    var marked = n.querySelectorAll(
      'a[data-nav="login"], a[data-nav="account"], a.site-auth-login'
    );
    if (marked.length) return Array.prototype.slice.call(marked);
    return Array.prototype.slice.call(n.querySelectorAll('a[href="/account"]'));
  }

  function setAuthEntriesVisible(show) {
    authEntryLinks().forEach(function (a) {
      a.hidden = !show;
    });
  }

  function deadOverlay() {
    var dead = document.getElementById("site-auth-chrome-overlay");
    if (dead && dead.parentNode) dead.parentNode.removeChild(dead);
  }

  function initialsFromName(name) {
    var parts = String(name || "").trim().split(/\s+/).filter(Boolean);
    if (parts.length >= 2) return (parts[0].charAt(0) + parts[1].charAt(0)).toUpperCase();
    if (parts.length === 1 && parts[0].length >= 1) return parts[0].slice(0, 2).toUpperCase();
    return "";
  }

  function identity(user) {
    if (!user) return null;
    if (user.photoURL) {
      return {
        kind: "photo",
        url: user.photoURL,
        label: user.displayName || user.email || tr("account", "Account"),
      };
    }
    var fromName = initialsFromName(user.displayName);
    if (fromName) return { kind: "text", text: fromName, label: user.displayName };
    var email = (user.email || "").trim();
    if (email.length >= 1) return { kind: "text", text: email.slice(0, 2).toUpperCase(), label: email };
    var phone = (user.phoneNumber || "").replace(/\D/g, "");
    if (phone.length >= 2) return { kind: "text", text: phone.slice(-2), label: user.phoneNumber };
    return { kind: "anon", label: tr("account", "Account") };
  }

  function personIcon() {
    var ns = "http://www.w3.org/2000/svg";
    var svg = document.createElementNS(ns, "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("width", "16");
    svg.setAttribute("height", "16");
    svg.setAttribute("aria-hidden", "true");
    var path = document.createElementNS(ns, "path");
    path.setAttribute("fill", "currentColor");
    path.setAttribute(
      "d",
      "M12 12a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zm0 2c-4.4 0-8 2.2-8 5v2h16v-2c0-2.8-3.6-5-8-5z"
    );
    svg.appendChild(path);
    return svg;
  }

  function ensureHtmlHost() {
    var n = htmlNav();
    if (!n) return null;
    var host = n.querySelector("#site-auth-chrome");
    if (!host) {
      host = el("span", { id: "site-auth-chrome", className: "site-auth-chrome" });
      var lang = n.querySelector("#site-lang-chrome");
      if (lang && lang.parentNode) lang.parentNode.insertBefore(host, lang);
      else n.appendChild(host);
    }
    return host;
  }

  function ensureFloatHost() {
    var host = document.getElementById(FLOAT_ID);
    if (!host) {
      host = el("div", {
        id: FLOAT_ID,
        className: "site-auth-chrome site-auth-chrome--float",
        hidden: true,
      });
      document.body.appendChild(host);
    }
    return host;
  }

  function removeFloatHost() {
    var host = document.getElementById(FLOAT_ID);
    if (host && host.parentNode) host.parentNode.removeChild(host);
  }

  function setMenuOpen(host, open) {
    if (!host) return;
    var menu = host.querySelector(".site-auth-menu");
    var who = host.querySelector(".site-auth-avatar");
    if (menu) menu.hidden = !open;
    if (who) who.setAttribute("aria-expanded", open ? "true" : "false");
  }

  function openHostMenu() {
    var host =
      document.getElementById(FLOAT_ID) || document.getElementById("site-auth-chrome");
    if (!host || !host.classList.contains("site-auth-chrome--menu")) return;
    setMenuOpen(host, true);
  }

  function buildAvatarMenu(user, auth, host) {
    host.textContent = "";
    host.className =
      host.id === FLOAT_ID
        ? "site-auth-chrome site-auth-chrome--float site-auth-chrome--menu"
        : "site-auth-chrome site-auth-chrome--menu";
    if (host.id === FLOAT_ID) host.hidden = false;

    var id = identity(user);
    var who;
    if (id.kind === "photo") {
      who = el("button", {
        type: "button",
        className: "site-auth-avatar site-auth-avatar--photo",
        title: id.label,
        "aria-label": id.label,
        "aria-haspopup": "menu",
        "aria-expanded": "false",
      });
      who.appendChild(
        el("img", {
          src: id.url,
          alt: "",
          width: "28",
          height: "28",
          referrerpolicy: "no-referrer",
        })
      );
    } else if (id.kind === "anon") {
      who = el("button", {
        type: "button",
        className: "site-auth-avatar site-auth-avatar--text site-auth-avatar--anon",
        title: id.label,
        "aria-label": id.label,
        "aria-haspopup": "menu",
        "aria-expanded": "false",
      });
      who.appendChild(personIcon());
    } else {
      who = el("button", {
        type: "button",
        className: "site-auth-avatar site-auth-avatar--text",
        title: id.label,
        "aria-label": id.label,
        text: id.text,
        "aria-haspopup": "menu",
        "aria-expanded": "false",
      });
    }

    var menu = el("div", {
      className: "site-auth-menu",
      role: "menu",
      hidden: true,
    });
    menu.appendChild(
      el("a", {
        className: "site-auth-menu-item",
        href: ACCOUNT,
        role: "menuitem",
        text: tr("account", "Account"),
      })
    );
    menu.appendChild(
      el("button", {
        type: "button",
        className: "site-auth-menu-item site-auth-logout",
        role: "menuitem",
        text: tr("acct_sign_out", "Sign out"),
        onClick: function () {
          setMenuOpen(host, false);
          if (auth && typeof auth.signOut === "function") auth.signOut().catch(function () {});
        },
      })
    );

    who.addEventListener("click", function (e) {
      e.preventDefault();
      e.stopPropagation();
      var open = menu.hidden;
      setMenuOpen(host, open);
    });

    host.appendChild(who);
    host.appendChild(menu);
  }

  function paint(user, auth) {
    try {
      deadOverlay();
      var nav = htmlNav();

      if (nav) {
        removeFloatHost();
        var host = ensureHtmlHost();
        if (!host) return;
        if (!user) {
          host.textContent = "";
          host.className = "site-auth-chrome";
          setAuthEntriesVisible(true);
          return;
        }
        setAuthEntriesVisible(false);
        buildAvatarMenu(user, auth, host);
        return;
      }

      // Makepad home (or other shell without HTML topnav).
      if (!user) {
        removeFloatHost();
        return;
      }
      if (!isMakepadShell() && location.pathname !== "/" && location.pathname !== "") {
        // Non-home page without topnav: still show float so session chrome exists.
      }
      buildAvatarMenu(user, auth, ensureFloatHost());
    } catch (_) {
      // Do not force signed-out chrome if painting the avatar failed.
    }
  }

  /** Drop `authmenu` from the hash; keep `l=` and `auth=`. */
  function clearAuthMenuHash() {
    var keep = (location.hash || "")
      .replace(/^#/, "")
      .split("&")
      .map(function (p) {
        return p.trim();
      })
      .filter(function (p) {
        return p && p.toLowerCase() !== "authmenu" && /^(auth|l)=/i.test(p);
      });
    var next = location.pathname + location.search + (keep.length ? "#" + keep.join("&") : "");
    try {
      history.replaceState(null, "", next);
    } catch (_) {}
  }

  function onAuthMenuHash() {
    var parts = (location.hash || "")
      .replace(/^#/, "")
      .split("&")
      .map(function (p) {
        return p.trim();
      })
      .filter(Boolean);
    if (parts.indexOf("authmenu") === -1) return;
    try {
      if (window.__SITE_AUTH__ && window.__SITE_AUTH__.currentUser) {
        paint(window.__SITE_AUTH__.currentUser, window.__SITE_AUTH__);
        openHostMenu();
      }
    } catch (_) {}
    clearAuthMenuHash();
  }

  function bind(auth) {
    try {
      paint(auth.currentUser || null, auth);
      if (bound) return;
      bound = true;
      window.addEventListener("site:i18n", function () {
        try {
          paint(auth.currentUser || null, auth);
        } catch (_) {}
      });
      window.addEventListener("pageshow", function () {
        try {
          paint(auth.currentUser || null, auth);
        } catch (_) {}
      });
      window.addEventListener("hashchange", onAuthMenuHash);
      if (!docCloserBound) {
        docCloserBound = true;
        document.addEventListener(
          "click",
          function (e) {
            var host =
              document.getElementById(FLOAT_ID) || document.getElementById("site-auth-chrome");
            if (!host || !host.classList.contains("site-auth-chrome--menu")) return;
            if (host.contains(e.target)) return;
            setMenuOpen(host, false);
          },
          true
        );
      }
      if (typeof auth.onAuthStateChanged === "function") {
        auth.onAuthStateChanged(
          function (user) {
            try {
              paint(user, auth);
            } catch (_) {}
          },
          function () {
            try {
              paint(null, auth);
            } catch (_) {}
          }
        );
      }
      window.__SITE_OPEN_AUTH_MENU__ = function () {
        try {
          if (auth.currentUser) {
            paint(auth.currentUser, auth);
            openHostMenu();
          }
        } catch (_) {}
      };
      onAuthMenuHash();
    } catch (_) {
      try {
        paint(null, auth);
      } catch (__) {}
    }
  }

  function start() {
    deadOverlay();
    var n = 0;
    var t = setInterval(function () {
      n += 1;
      if (window.__SITE_AUTH__) {
        clearInterval(t);
        try {
          bind(window.__SITE_AUTH__);
        } catch (_) {
          try {
            paint(null, null);
          } catch (__) {}
        }
        return;
      }
      if (n > 100) {
        clearInterval(t);
        // No auth on this page — leave HTML Login visible; no makepad float.
        if (htmlNav()) {
          try {
            paint(null, null);
          } catch (_) {}
        }
      }
    }, 50);
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
