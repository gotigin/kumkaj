/**
 * Auth chrome for HTML topnav only.
 * Login is a real <a data-nav="login"> nav item. This script only swaps it
 * for avatar + click-to-open Account / Sign out menu when signed in.
 * Its words are the site's keys `account` and `acct_sign_out` (site-i18n.js
 * paints them in the visitor's language; English without it).
 */
(function () {
  "use strict";

  var ACCOUNT =
    (typeof window !== "undefined" && window.__SITE_ACCOUNT_HREF__) || "/account";

  /** Site copy in the shown language (site-i18n.js), else the English. */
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

  function nav() {
    // Prefer .topnav: legal pages wrap it in <header class="topbar">, and
    // querySelector(".topnav, .topbar") would return the outer header first —
    // insertBefore(host, #site-lang-chrome) then throws NotFoundError because
    // the lang slot is a child of .topnav, not of .topbar.
    return document.querySelector(".topnav") || document.querySelector(".topbar");
  }

  function loginLink() {
    var n = nav();
    if (!n) return null;
    return n.querySelector('a[data-nav="login"], a.site-auth-login, a[href="/account"]');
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
      return { kind: "photo", url: user.photoURL, label: user.displayName || user.email || tr("account", "Account") };
    }
    var fromName = initialsFromName(user.displayName);
    if (fromName) return { kind: "text", text: fromName, label: user.displayName };
    var email = (user.email || "").trim();
    if (email.length >= 1) return { kind: "text", text: email.slice(0, 2).toUpperCase(), label: email };
    var phone = (user.phoneNumber || "").replace(/\D/g, "");
    if (phone.length >= 2) return { kind: "text", text: phone.slice(-2), label: user.phoneNumber };
    // No name, email or phone (an anonymous session): a person icon, not
    // an English word in the bar.
    return { kind: "anon", label: tr("account", "Account") };
  }

  /** A person outline (16 px, currentColor) for a session with no name. */
  function personIcon() {
    var ns = "http://www.w3.org/2000/svg";
    var svg = document.createElementNS(ns, "svg");
    svg.setAttribute("viewBox", "0 0 24 24");
    svg.setAttribute("width", "16");
    svg.setAttribute("height", "16");
    svg.setAttribute("aria-hidden", "true");
    var path = document.createElementNS(ns, "path");
    path.setAttribute("fill", "currentColor");
    path.setAttribute("d", "M12 12a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zm0 2c-4.4 0-8 2.2-8 5v2h16v-2c0-2.8-3.6-5-8-5z");
    svg.appendChild(path);
    return svg;
  }

  function ensureHost() {
    var n = nav();
    if (!n) return null;
    var host = n.querySelector("#site-auth-chrome");
    if (!host) {
      host = el("span", { id: "site-auth-chrome", className: "site-auth-chrome" });
      var lang = n.querySelector("#site-lang-chrome");
      // Insert beside the lang slot in whatever parent actually owns it.
      if (lang && lang.parentNode) lang.parentNode.insertBefore(host, lang);
      else n.appendChild(host);
    }
    return host;
  }

  function paint(user, auth) {
    try {
    deadOverlay();
    var n = nav();
    if (!n) return;
    var link = loginLink();
    var host = ensureHost();
    if (!host) return;

    if (!user) {
      host.textContent = "";
      if (link) link.hidden = false;
      return;
    }

    if (link) link.hidden = true;
    host.textContent = "";
    host.className = "site-auth-chrome site-auth-chrome--menu";

    var id = identity(user);
    var who;
    if (id.kind === "photo") {
      who = el("button", {
        type: "button",
        className: "site-auth-avatar site-auth-avatar--photo",
        title: id.label,
        "aria-haspopup": "menu",
        "aria-expanded": "false",
      });
      who.appendChild(
        el("img", { src: id.url, alt: "", width: "28", height: "28", referrerpolicy: "no-referrer" })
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
          menu.hidden = true;
          who.setAttribute("aria-expanded", "false");
          if (auth && typeof auth.signOut === "function") auth.signOut().catch(function () {});
        },
      })
    );

    who.addEventListener("click", function (e) {
      e.preventDefault();
      e.stopPropagation();
      var open = menu.hidden;
      menu.hidden = !open;
      who.setAttribute("aria-expanded", open ? "true" : "false");
    });

    host.appendChild(who);
    host.appendChild(menu);
    } catch (_) {
      try {
        deadOverlay();
        var nFail = nav();
        if (!nFail) return;
        var linkFail = loginLink();
        var hostFail = ensureHost();
        if (hostFail) hostFail.textContent = "";
        if (linkFail) linkFail.hidden = false;
      } catch (__) {}
    }
  }

  function bind(auth) {
    try {
      paint(auth.currentUser || null, auth);
      // The menu's words follow a language change (site-i18n.js has then
      // repainted the page from the new pack).
      window.addEventListener("site:i18n", function () {
        try {
          paint(auth.currentUser || null, auth);
        } catch (_) {}
      });
      if (typeof auth.onAuthStateChanged === "function") {
        auth.onAuthStateChanged(
          function (user) {
            try {
              paint(user, auth);
            } catch (_) {
              try {
                paint(null, auth);
              } catch (__) {}
            }
          },
          function () {
            try {
              paint(null, auth);
            } catch (_) {}
          }
        );
      }
    } catch (_) {
      try {
        paint(null, auth);
      } catch (__) {}
    }
  }

  function start() {
    deadOverlay();
    if (!nav()) return;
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
        paint(null, null);
      }
    }, 50);
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", start);
  else start();
})();
