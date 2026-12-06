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

/** Shop lineage id (books file). Checkout attaches live cloud to this, not to the account. */
export function isBooksId(value) {
  return /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(
    String(value || "").trim()
  );
}

/**
 * Cart policy: live cloud is one line per shop (`booksId`), not one SKU per account.
 * The same books id replaces (reconfigure). A different books id is another shop.
 * Support-only for a shop that already has live cloud in the cart is refused.
 * Unscoped support (no books id) is at most one line, and only when the cart
 * has no live cloud.
 *
 * @returns {{ ok: boolean, reason?: string, lines: object[] }}
 */
export function mergeShopCartLine(lines, line) {
  const current = Array.isArray(lines) ? lines.filter((l) => l && typeof l === "object") : [];
  if (!line || (line.offer !== "live_cloud" && line.offer !== "support_only")) {
    return { ok: false, reason: "unknown_offer", lines: current };
  }
  const booksId = String(line.booksId || "").trim();
  const hasBooks = isBooksId(booksId);
  if (booksId && !hasBooks) {
    return { ok: false, reason: "books_id_required", lines: current };
  }

  if (line.offer === "live_cloud") {
    if (!hasBooks) return { ok: false, reason: "books_id_required", lines: current };
    const kept = current.filter((l) => {
      if (l.offer === "live_cloud" && l.booksId === booksId) return false;
      if (l.offer === "support_only" && l.booksId === booksId) return false;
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
    if (current.some((l) => l.offer === "live_cloud" && l.booksId === booksId)) {
      return { ok: false, reason: "support_included", lines: current };
    }
    const kept = current.filter((l) => !(l.offer === "support_only" && l.booksId === booksId));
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
