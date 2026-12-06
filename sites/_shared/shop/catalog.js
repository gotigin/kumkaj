/**
 * Shared catalog shape — keep in sync with docs/CLOUD_PLANS.md.
 * Product sites may copy or import; Khaynjo ships configure first.
 */

export const PRICING = {
  floorPaise: 150_000,
  quotaPaisePerGb: 30_000,
  speedPaisePerMbps: 60_000,
  supportPaise: 300_000,
  minQuotaGb: 10,
  stepQuotaGb: 1,
  minSpeedMbps: 2.5,
  stepSpeedMbps: 0.5,
};

export function liveCloudPaise(quotaGb, speedMbps) {
  const gb = Math.max(PRICING.minQuotaGb, Math.round(quotaGb));
  const half = Math.round(speedMbps / PRICING.stepSpeedMbps);
  const mbps = Math.max(PRICING.minSpeedMbps, half * PRICING.stepSpeedMbps);
  return (
    PRICING.floorPaise +
    gb * PRICING.quotaPaisePerGb +
    Math.round(mbps * PRICING.speedPaisePerMbps) +
    PRICING.supportPaise
  );
}

export function minLivePaise() {
  return liveCloudPaise(PRICING.minQuotaGb, PRICING.minSpeedMbps);
}

export const CLOUD_CATALOG = [
  {
    id: "free",
    title: "Free forever",
    blurb: "Full local product on your devices. No cloud fee.",
    priceInrPaise: 0,
    quotaGb: null,
    sellable: false,
    quoteOnly: false,
  },
  {
    id: "live_cloud",
    title: "Live cloud",
    blurb: "Configure quota and sync speed for one shop. Dedicated support included. Add another line for each extra shop.",
    priceInrPaise: minLivePaise(),
    quotaGb: PRICING.minQuotaGb,
    sellable: true,
    quoteOnly: false,
    /** One account may buy several; each line maps to a books_id at checkout. */
    multiShop: true,
  },
  {
    id: "support_only",
    title: "Dedicated support only",
    blurb: "Online support without live sync — not an add-on to live cloud. Unused days credit if you add cloud later.",
    priceInrPaise: PRICING.supportPaise,
    quotaGb: null,
    sellable: true,
    quoteOnly: false,
  },
  {
    id: "custom",
    title: "Custom",
    blurb: "Agreed quota, speed, and support. Quote may be below the self-serve minimum or above.",
    priceInrPaise: null,
    quotaGb: null,
    sellable: false,
    quoteOnly: true,
  },
];

export function formatInrPaise(paise) {
  if (paise == null) return "Quote";
  if (paise === 0) return "₹0";
  return `₹${(paise / 100).toLocaleString("en-IN")}/yr ex-tax`;
}

/**
 * A books id as it is stored, compared and sent: trimmed, lower case. The
 * cloud reads `AAAA…` and `aaaa…` as one shop, so the pages must too.
 */
export function normalizeBooksId(value) {
  return String(value ?? "").trim().toLowerCase();
}

/** Shop lineage id (books file). Checkout attaches live cloud to this, not to the account. */
export function isBooksId(value) {
  return /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(
    normalizeBooksId(value)
  );
}

/** The normalised id when `value` is a whole books id, else "". */
export function validBooksId(value) {
  const id = normalizeBooksId(value);
  return isBooksId(id) ? id : "";
}

/**
 * Quota as the cloud accepts it: a whole step, never under the minimum, and
 * never over `pricing.maxQuotaGb` where a page sets one. Not a number → the
 * minimum.
 */
export function snapQuotaGb(value, pricing = PRICING) {
  return snapToStep(value, pricing.minQuotaGb, pricing.stepQuotaGb, pricing.maxQuotaGb);
}

/** Speed as the cloud accepts it (half-Mbps steps); same rule as `snapQuotaGb`. */
export function snapSpeedMbps(value, pricing = PRICING) {
  return snapToStep(value, pricing.minSpeedMbps, pricing.stepSpeedMbps, pricing.maxSpeedMbps);
}

function snapToStep(value, min, step, max) {
  const n = typeof value === "string" && !value.trim() ? NaN : Number(value);
  if (!Number.isFinite(n)) return min;
  let snapped = Math.max(min, Math.round(n / step) * step);
  if (Number.isFinite(max)) snapped = Math.min(max, snapped);
  return snapped;
}

const CART_OFFERS = ["live_cloud", "support_only"];

/** Where a product's cart is kept (localStorage). The shop page writes it; the
 * account page takes a paid line out of it. */
export function cartStorageKey(product) {
  return `kumkaj.cloud.cart.${product}.v4`;
}

/** Where the shop page keeps the Books id field for the tab (sessionStorage). */
export function shopBooksStorageKey(product) {
  return `kumkaj.cloud.shop.books.${product}`;
}

/**
 * What a cart line is, whatever its quota or price: the offer and the shop.
 * A support line with no shop ("unscoped") is its own line.
 */
export function cartLineKey(line) {
  if (!line || typeof line !== "object") return "";
  return `${String(line.offer || "")}|${validBooksId(line.booksId)}`;
}

const isAmount = (v) => typeof v === "number" && Number.isFinite(v);

function cleanCartLine(entry) {
  if (!entry || typeof entry !== "object" || Array.isArray(entry)) return null;
  if (!CART_OFFERS.includes(entry.offer)) return null;
  if (!isAmount(entry.priceInrPaise) || entry.priceInrPaise < 0) return null;
  const typed = entry.booksId == null ? "" : entry.booksId;
  if (typeof typed !== "string") return null;
  const booksId = validBooksId(typed);
  if (normalizeBooksId(typed) && !booksId) return null;
  if (entry.offer === "live_cloud") {
    if (!booksId) return null;
    if (!isAmount(entry.quotaGb) || entry.quotaGb <= 0) return null;
    if (!isAmount(entry.speedMbps) || entry.speedMbps <= 0) return null;
    return {
      offer: "live_cloud",
      booksId,
      quotaGb: entry.quotaGb,
      speedMbps: entry.speedMbps,
      priceInrPaise: entry.priceInrPaise,
    };
  }
  return booksId
    ? { offer: "support_only", booksId, priceInrPaise: entry.priceInrPaise }
    : { offer: "support_only", priceInrPaise: entry.priceInrPaise };
}

/**
 * Cart lines the pages can trust, from anything a store or an older page
 * left: unknown offers, numbers that are not numbers, bad ids and non-objects
 * are dropped; ids come back normalised; of two lines that are the same line
 * (`cartLineKey`) the later one stays.
 */
export function cleanCartLines(value) {
  if (!Array.isArray(value)) return [];
  const out = [];
  for (const entry of value) {
    const line = cleanCartLine(entry);
    if (!line) continue;
    const key = cartLineKey(line);
    const at = out.findIndex((l) => cartLineKey(l) === key);
    if (at >= 0) out.splice(at, 1);
    out.push(line);
  }
  return out;
}

/** The stored cart text → cart lines (`cleanCartLines`); never throws. */
export function parseStoredCart(raw) {
  if (typeof raw !== "string" || !raw) return [];
  try {
    return cleanCartLines(JSON.parse(raw));
  } catch {
    return [];
  }
}

/** Cart lines → the text that is stored. */
export function serializeCart(lines) {
  return JSON.stringify(cleanCartLines(lines));
}

/** The cart line that is `identity`'s line (same offer, same shop), else null. */
export function findCartLine(lines, identity) {
  const key = cartLineKey(identity);
  return cleanCartLines(lines).find((l) => cartLineKey(l) === key) || null;
}

/**
 * The cart without `identity`'s line. By what the line is, never by its row
 * number: another tab may have changed the cart since the row was painted.
 */
export function removeCartLine(lines, identity) {
  const key = cartLineKey(identity);
  return cleanCartLines(lines).filter((l) => cartLineKey(l) !== key);
}

/**
 * The line a Checkout control pays: a line's own control pays that line (null
 * when the line is no longer in the cart); the cart's one control pays the
 * first line.
 */
export function lineToPay(lines, identity) {
  const current = cleanCartLines(lines);
  if (identity == null) return current[0] || null;
  return findCartLine(current, identity);
}

/** The address parameters that ask the account page for a checkout. */
export const CHECKOUT_PARAMS = ["checkout", "gb", "mbps", "books"];

/** A cart line → the `[name, value]` pairs the account page is opened with. */
export function checkoutParamsForLine(line) {
  const pairs = [["checkout", String(line.offer)]];
  if (line.offer === "live_cloud") {
    pairs.push(["gb", String(line.quotaGb)], ["mbps", String(line.speedMbps)]);
  }
  const booksId = validBooksId(line.booksId);
  if (booksId) pairs.push(["books", booksId]);
  return pairs;
}

/**
 * The checkout an address asks for (`?checkout=…&gb=…&mbps=…&books=…`), or
 * null when it asks for none the site sells. Quota and speed are snapped the
 * way the shop sliders snap them; the id is normalised but not judged here —
 * the cloud answers for an id it does not accept.
 */
export function checkoutRequestFromSearch(search, pricing = PRICING) {
  const params = new URLSearchParams(String(search || ""));
  const offer = (params.get("checkout") || "").trim().toLowerCase();
  if (!CART_OFFERS.includes(offer)) return null;
  const request = { offer, booksId: normalizeBooksId(params.get("books")) };
  if (offer === "live_cloud") {
    request.quotaGb = snapQuotaGb(params.get("gb"), pricing);
    request.speedMbps = snapSpeedMbps(params.get("mbps"), pricing);
  }
  return request;
}

/**
 * The body of `POST /v1/billing/checkout`. `books_id` only when there is one
 * (a cloud that knows nothing of shops ignores it).
 */
export function checkoutPayload(request, provider, pricing = PRICING) {
  const payload = { plan_id: request.offer, provider };
  if (request.offer === "live_cloud") {
    payload.quota_gb = snapQuotaGb(request.quotaGb, pricing);
    payload.speed_mbps = snapSpeedMbps(request.speedMbps, pricing);
  }
  const booksId = normalizeBooksId(request.booksId);
  if (booksId) payload.books_id = booksId;
  return payload;
}

/**
 * Whether the cloud's answer to the checkout call ends the request the
 * address carried: it started the checkout (2xx) or refused it (4xx). A
 * sign-in that ran out, a busy or a failing cloud does not — a reload asks
 * again.
 */
export function checkoutAnswerSettles(httpStatus) {
  const status = Number(httpStatus);
  if (status >= 200 && status < 300) return true;
  if (status === 401 || status === 408 || status === 429) return false;
  return status >= 400 && status < 500;
}

/** The shop the address names (`/shop?books=<id>`, as the app opens it), else "". */
export function booksIdFromSearch(search) {
  return validBooksId(new URLSearchParams(String(search || "")).get("books"));
}

/**
 * The Books id field when the shop page opens: the id in the address, else
 * the one kept for this tab, else empty. Anything that is not a whole id is
 * ignored.
 */
export function booksIdAtOpen(search, kept) {
  return booksIdFromSearch(search) || validBooksId(kept);
}

/**
 * What the shop page keeps for the tab while the Books id field is typed in:
 * a whole id (normalised), "" once the field is empty, null — keep what is
 * kept — while the id is half typed.
 */
export function booksIdToKeep(typed) {
  const id = normalizeBooksId(typed);
  if (!id) return "";
  return isBooksId(id) ? id : null;
}

/** `href` as path + query + hash, without the named query parameters. */
export function addressWithout(href, names) {
  const u = new URL(String(href || "/"), "http://localhost");
  for (const name of names) u.searchParams.delete(name);
  return u.pathname + u.search + u.hash;
}

/**
 * Cart policy: live cloud is one line per shop (`booksId`), not one SKU per account.
 * The same books id replaces (reconfigure). A different books id is another shop.
 * Support-only for a shop that already has live cloud in the cart is refused.
 * Unscoped support (no books id) is at most one line, and only when the cart
 * has no live cloud. Ids are compared and stored normalised (`normalizeBooksId`).
 *
 * @returns {{ ok: boolean, reason?: string, lines: object[] }}
 */
export function mergeShopCartLine(lines, line) {
  const current = Array.isArray(lines) ? lines.filter((l) => l && typeof l === "object") : [];
  if (!line || (line.offer !== "live_cloud" && line.offer !== "support_only")) {
    return { ok: false, reason: "unknown_offer", lines: current };
  }
  const booksId = normalizeBooksId(line.booksId);
  const hasBooks = isBooksId(booksId);
  if (booksId && !hasBooks) {
    return { ok: false, reason: "books_id_required", lines: current };
  }
  const sameShop = (l) => normalizeBooksId(l.booksId) === booksId;

  if (line.offer === "live_cloud") {
    if (!hasBooks) return { ok: false, reason: "books_id_required", lines: current };
    const kept = current.filter((l) => {
      if (l.offer === "live_cloud" && sameShop(l)) return false;
      if (l.offer === "support_only" && sameShop(l)) return false;
      if (l.offer === "support_only" && !isBooksId(l.booksId)) return false;
      return true;
    });
    kept.push({
      offer: "live_cloud",
      booksId,
      quotaGb: line.quotaGb,
      speedMbps: line.speedMbps,
      priceInrPaise: line.priceInrPaise,
    });
    return { ok: true, lines: kept };
  }

  if (hasBooks) {
    if (current.some((l) => l.offer === "live_cloud" && sameShop(l))) {
      return { ok: false, reason: "support_included", lines: current };
    }
    const kept = current.filter((l) => !(l.offer === "support_only" && sameShop(l)));
    kept.push({
      offer: "support_only",
      booksId,
      priceInrPaise: line.priceInrPaise,
    });
    return { ok: true, lines: kept };
  }

  if (current.some((l) => l.offer === "live_cloud")) {
    return { ok: false, reason: "support_included", lines: current };
  }
  const kept = current.filter((l) => !(l.offer === "support_only" && !isBooksId(l.booksId)));
  kept.push({ offer: "support_only", priceInrPaise: line.priceInrPaise });
  return { ok: true, lines: kept };
}
