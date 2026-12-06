// Khaynjo Cloud shop — configure quota + speed, or support-only / Custom.
import {
  CLOUD_CATALOG,
  PRICING,
  liveCloudPaise,
  formatInrPaise as formatInrPaiseEn,
} from "./shop-catalog.js";
import { isBooksId, mergeShopCartLine } from "../../_shared/shop/catalog.js";

const $ = (id) => document.getElementById(id);

const T = (key, english) =>
  typeof window !== "undefined" && typeof window.siteT === "function"
    ? window.siteT(key, english)
    : english;

function priceText(paise) {
  if (paise == null) return T("price_quote", "Quote");
  if (paise === 0) return "₹0";
  return T("price_per_year", "₹{amount}/yr ex-tax").replace(
    "{amount}",
    (paise / 100).toLocaleString("en-IN")
  );
}

const planTitle = (item) => T(`plan_${item.id}_title`, item.title);
const planBlurb = (item) => T(`plan_${item.id}_blurb`, item.blurb);

const PRODUCT =
  (typeof window !== "undefined" && window.__KUMKAJ_PRODUCT__) || "khaynjo";
const PRICES_READY =
  typeof window !== "undefined" ? window.__KUMKAJ_PRICES_READY__ !== false : true;
const SUPPORT_MAIL =
  (typeof window !== "undefined" && window.__KUMKAJ_SUPPORT_MAIL__) ||
  "support@gotigin.com";
const ACCOUNT_HREF =
  (typeof window !== "undefined" && window.__KUMKAJ_ACCOUNT_HREF__) || "/account";

const CART_KEY = `kumkaj.cloud.cart.${PRODUCT}.v4`;

let memoryCart = null;
let storageWarned = false;
let liveGb = PRICING.minQuotaGb;
let liveMbps = PRICING.minSpeedMbps;
let shopBooksId = "";

function storageRefused(err) {
  if (storageWarned) return;
  storageWarned = true;
  console.warn(
    "shop: site storage unavailable, the cart is kept for this page only:",
    err?.name || err
  );
}

function loadCart() {
  if (memoryCart) return memoryCart.slice();
  let raw = null;
  try {
    raw = localStorage.getItem(CART_KEY);
  } catch (err) {
    storageRefused(err);
    return [];
  }
  try {
    const parsed = raw ? JSON.parse(raw) : [];
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

function saveCart(lines) {
  try {
    localStorage.setItem(CART_KEY, JSON.stringify(lines));
    memoryCart = null;
  } catch (err) {
    storageRefused(err);
    memoryCart = lines.slice();
  }
}

function showMsg(el, text, kind) {
  if (!el) return;
  el.textContent = text || "";
  el.hidden = !text;
  el.classList.toggle("shop-error", kind === "error");
  el.classList.toggle("shop-ok", kind === "ok");
}

function snapMbps(v) {
  const half = Math.round(Number(v) / PRICING.stepSpeedMbps);
  return Math.min(
    PRICING.maxSpeedMbps,
    Math.max(PRICING.minSpeedMbps, half * PRICING.stepSpeedMbps)
  );
}

function snapGb(v) {
  const n = Math.round(Number(v));
  return Math.min(PRICING.maxQuotaGb, Math.max(PRICING.minQuotaGb, n));
}

function liveLineLabel(gb, mbps, booksId) {
  const base = T("shop_live_line", "Live cloud · {gb} GB · {mbps} Mbps")
    .replace("{gb}", String(gb))
    .replace("{mbps}", String(mbps));
  const id = String(booksId || "").trim();
  return id ? `${base} · ${id.slice(0, 8)}` : base;
}

function paintCatalog() {
  const root = $("shop-catalog");
  if (!root) return;
  root.innerHTML = "";
  for (const item of CLOUD_CATALOG) {
    const card = document.createElement("article");
    card.className = "shop-card";
    card.dataset.planId = item.id;

    if (item.configure) {
      card.innerHTML = `
        <h2>${planTitle(item)}</h2>
        <p class="shop-blurb">${planBlurb(item)}</p>
        <div class="shop-configure" id="shop-configure">
          <label class="shop-slider-label" for="shop-books-id">
            <span>${T("shop_books_id", "Books id")}</span>
          </label>
          <input type="text" id="shop-books-id" name="books_id" autocomplete="off" spellcheck="false" value="${shopBooksId.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]))}" />
          <label class="shop-slider-label">
            <span>${T("shop_quota_label", "Quota (GB)")}</span>
            <strong id="shop-gb-val">${liveGb}</strong>
          </label>
          <input type="range" id="shop-gb" min="${PRICING.minQuotaGb}" max="${PRICING.maxQuotaGb}" step="${PRICING.stepQuotaGb}" value="${liveGb}" />
          <label class="shop-slider-label">
            <span>${T("shop_speed_label", "Speed (Mbps)")}</span>
            <strong id="shop-mbps-val">${liveMbps}</strong>
          </label>
          <input type="range" id="shop-mbps" min="${PRICING.minSpeedMbps}" max="${PRICING.maxSpeedMbps}" step="${PRICING.stepSpeedMbps}" value="${liveMbps}" />
          <p class="shop-price" id="shop-live-price">${priceText(liveCloudPaise(liveGb, liveMbps))}</p>
          <p class="shop-hint">${T(
            "shop_configure_hint",
            "Floor ₹1,500 + ₹300/GB + ₹600/Mbps + support ₹3,000 (ex-tax). Tax at checkout."
          )}</p>
        </div>
      `;
      const actions = document.createElement("div");
      actions.className = "shop-card-actions";
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn btn-primary";
      btn.textContent = PRICES_READY
        ? T("shop_add_to_cart", "Add to cart")
        : T("shop_notify_later", "Notify me later");
      btn.disabled = !PRICES_READY;
      btn.addEventListener("click", () =>
        addToCart({
          offer: "live_cloud",
          booksId: shopBooksId,
          quotaGb: liveGb,
          speedMbps: liveMbps,
          priceInrPaise: liveCloudPaise(liveGb, liveMbps),
        })
      );
      actions.appendChild(btn);
      card.appendChild(actions);
      root.appendChild(card);
      wireConfigure(card);
      continue;
    }

    const priceLabel =
      !PRICES_READY && item.sellable
        ? T("shop_pricing_soon", "Pricing coming soon")
        : priceText(item.priceInrPaise);
    const actions = document.createElement("div");
    actions.className = "shop-card-actions";
    if (item.quoteOnly) {
      const a = document.createElement("a");
      a.className = "btn btn-ghost";
      a.href = `mailto:${SUPPORT_MAIL}?subject=${encodeURIComponent(
        `${PRODUCT} Custom cloud quote`
      )}`;
      a.textContent = T("shop_request_quote", "Request quote");
      actions.appendChild(a);
    } else if (item.sellable) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "btn btn-primary";
      btn.textContent = PRICES_READY
        ? T("shop_add_to_cart", "Add to cart")
        : T("shop_notify_later", "Notify me later");
      btn.disabled = !PRICES_READY;
      btn.addEventListener("click", () =>
        addToCart({
          offer: item.id,
          booksId: shopBooksId,
          priceInrPaise: item.priceInrPaise,
        })
      );
      actions.appendChild(btn);
    } else {
      const span = document.createElement("span");
      span.className = "shop-pill";
      span.textContent = T("shop_included", "Included");
      actions.appendChild(span);
    }
    card.innerHTML = `<h2>${planTitle(item)}</h2><p class="shop-blurb">${planBlurb(item)}</p><p class="shop-price">${priceLabel}</p>`;
    card.appendChild(actions);
    root.appendChild(card);
  }
}

function wireConfigure(card) {
  const gb = card.querySelector("#shop-gb");
  const mbps = card.querySelector("#shop-mbps");
  const books = card.querySelector("#shop-books-id");
  const gbVal = card.querySelector("#shop-gb-val");
  const mbpsVal = card.querySelector("#shop-mbps-val");
  const priceEl = card.querySelector("#shop-live-price");
  const sync = () => {
    liveGb = snapGb(gb.value);
    liveMbps = snapMbps(mbps.value);
    shopBooksId = String(books?.value || "").trim();
    gb.value = String(liveGb);
    mbps.value = String(liveMbps);
    if (gbVal) gbVal.textContent = String(liveGb);
    if (mbpsVal) mbpsVal.textContent = String(liveMbps);
    if (priceEl) priceEl.textContent = priceText(liveCloudPaise(liveGb, liveMbps));
  };
  gb?.addEventListener("input", sync);
  mbps?.addEventListener("input", sync);
  books?.addEventListener("input", sync);
}

function addToCart(line) {
  if (!PRICES_READY) return;
  const booksId = String(line.booksId || shopBooksId || "").trim();
  const merged = mergeShopCartLine(loadCart(), { ...line, booksId });
  if (!merged.ok) {
    const booksInput = document.getElementById("shop-books-id");
    if (merged.reason === "books_id_required" && booksInput) {
      booksInput.setCustomValidity(T("shop_books_id", "Books id"));
      booksInput.reportValidity();
      booksInput.setCustomValidity("");
    }
    if (merged.reason === "support_included") {
      showMsg(
        $("shop-status"),
        T(
          "shop_support_tied",
          "Live cloud already includes dedicated support — not added as a separate line."
        ),
        "error"
      );
    }
    return;
  }
  saveCart(merged.lines);
  paintCart();
  const label =
    line.offer === "live_cloud"
      ? liveLineLabel(line.quotaGb, line.speedMbps, booksId)
      : planTitle(CLOUD_CATALOG.find((p) => p.id === line.offer) || { id: line.offer, title: line.offer });
  showMsg(
    $("shop-status"),
    T("shop_in_cart", "{plan} is in your cart.").replace("{plan}", label),
    "ok"
  );
}

function removeFromCart(index) {
  const lines = loadCart();
  if (index < 0 || index >= lines.length) {
    saveCart([]);
  } else {
    lines.splice(index, 1);
    saveCart(lines);
  }
  paintCart();
}

function paintCart() {
  const root = $("shop-cart-lines");
  const checkout = $("shop-checkout");
  const empty = $("shop-cart-empty");
  if (!root) return;
  const lines = loadCart();
  root.innerHTML = "";
  if (!lines.length) {
    if (empty) empty.hidden = false;
    if (checkout) checkout.disabled = true;
    return;
  }
  if (empty) empty.hidden = true;
  if (checkout) checkout.disabled = !PRICES_READY;
  lines.forEach((line, index) => {
    const row = document.createElement("div");
    row.className = "shop-cart-row";
    const label =
      line.offer === "live_cloud"
        ? liveLineLabel(line.quotaGb, line.speedMbps, line.booksId)
        : planTitle(
            CLOUD_CATALOG.find((p) => p.id === line.offer) || {
              id: line.offer,
              title: line.offer,
            }
          );
    row.innerHTML = `<strong>${label}</strong><span>${priceText(line.priceInrPaise)}</span>`;
    const rm = document.createElement("button");
    rm.type = "button";
    rm.className = "btn btn-ghost";
    rm.textContent = T("shop_remove", "Remove");
    rm.addEventListener("click", () => removeFromCart(index));
    row.appendChild(rm);
    root.appendChild(row);
  });
}

function goCheckout() {
  const lines = loadCart();
  if (!lines.length) {
    showMsg($("shop-status"), T("shop_cart_is_empty", "Cart is empty."), "error");
    return;
  }
  if (!PRICES_READY) {
    showMsg(
      $("shop-status"),
      T(
        "shop_prices_unpublished",
        "Self-serve prices are not published for this product yet. Request a Custom quote or check back later."
      ),
      "error"
    );
    return;
  }
  // Pay the first cart line; other lines stay for a later checkout.
  const line = lines[0];
  const u = new URL(ACCOUNT_HREF, window.location.origin);
  u.searchParams.set("checkout", line.offer);
  if (line.offer === "live_cloud") {
    u.searchParams.set("gb", String(line.quotaGb));
    u.searchParams.set("mbps", String(line.speedMbps));
  }
  if (isBooksId(line.booksId)) {
    u.searchParams.set("books", line.booksId);
  }
  window.location.href = u.pathname + u.search + u.hash;
}

function boot() {
  paintCatalog();
  paintCart();
  window.addEventListener("site:i18n", () => {
    paintCatalog();
    paintCart();
  });
  $("shop-checkout")?.addEventListener("click", goCheckout);
  $("shop-clear")?.addEventListener("click", () => {
    saveCart([]);
    paintCart();
    showMsg($("shop-status"), T("shop_cart_cleared", "Cart cleared."), "ok");
  });
}

if (document.readyState === "loading") {
  document.addEventListener("DOMContentLoaded", boot);
} else {
  boot();
}

// Keep English helper available for tests / debugging.
void formatInrPaiseEn;
