import assert from "node:assert/strict";
import {
  CHECKOUT_PARAMS,
  CLOUD_CATALOG,
  addressWithout,
  booksIdAtOpen,
  booksIdFromSearch,
  booksIdToKeep,
  cartLineKey,
  cartStorageKey,
  checkoutAnswerSettles,
  checkoutParamsForLine,
  checkoutPayload,
  checkoutRequestFromSearch,
  cleanCartLines,
  findCartLine,
  formatInrPaise,
  isBooksId,
  lineToPay,
  liveCloudPaise,
  mergeShopCartLine,
  minLivePaise,
  normalizeBooksId,
  parseStoredCart,
  PRICING,
  removeCartLine,
  serializeCart,
  shopBooksStorageKey,
  snapQuotaGb,
  snapSpeedMbps,
  validBooksId,
} from "./catalog.js";

assert.equal(CLOUD_CATALOG.length, 4);
assert.deepEqual(
  CLOUD_CATALOG.map((p) => p.id),
  ["free", "live_cloud", "support_only", "custom"]
);
assert.ok(CLOUD_CATALOG.find((p) => p.id === "live_cloud").sellable);
assert.ok(
  CLOUD_CATALOG.find((p) => p.id === "live_cloud").multiShop,
  "live_cloud allows several shops per account"
);
assert.ok(CLOUD_CATALOG.find((p) => p.id === "support_only").sellable);
assert.ok(CLOUD_CATALOG.find((p) => p.id === "custom").quoteOnly);
assert.ok(!CLOUD_CATALOG.find((p) => p.id === "free").sellable);
assert.equal(minLivePaise(), 900_000);
assert.equal(liveCloudPaise(10, 2.5), 900_000);
assert.equal(liveCloudPaise(11, 3.0), 900_000 + 30_000 + 30_000);
assert.equal(PRICING.stepQuotaGb, 1);
assert.equal(PRICING.stepSpeedMbps, 0.5);
assert.equal(formatInrPaise(900_000), "₹9,000/yr ex-tax");
assert.equal(formatInrPaise(null), "Quote");
assert.ok(
  !/\bLAN\b/i.test(CLOUD_CATALOG.find((p) => p.id === "free").blurb),
  "free blurb must not mention LAN (shop copy)"
);

const shopA = "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee";
const shopB = "bbbbbbbb-cccc-4ddd-8eee-ffffffffffff";
assert.equal(isBooksId(shopA), true);
assert.equal(isBooksId("not-a-shop"), false);
assert.equal(
  mergeShopCartLine([], { offer: "live_cloud", quotaGb: 10, speedMbps: 2.5 }).reason,
  "books_id_required"
);
assert.equal(
  mergeShopCartLine([], { offer: "support_only", booksId: "nope", priceInrPaise: 300_000 }).reason,
  "books_id_required"
);

let cart = mergeShopCartLine([], {
  offer: "live_cloud",
  booksId: shopA,
  quotaGb: 10,
  speedMbps: 2.5,
  priceInrPaise: 900_000,
});
assert.equal(cart.ok, true);
cart = mergeShopCartLine(cart.lines, {
  offer: "live_cloud",
  booksId: shopB,
  quotaGb: 20,
  speedMbps: 2.5,
  priceInrPaise: 1_200_000,
});
assert.equal(cart.lines.length, 2, "two live_cloud shops stay in the cart");
assert.deepEqual(
  cart.lines.map((l) => l.booksId).sort(),
  [shopA, shopB]
);
cart = mergeShopCartLine(cart.lines, {
  offer: "live_cloud",
  booksId: shopA,
  quotaGb: 12,
  speedMbps: 3,
  priceInrPaise: 990_000,
});
assert.equal(cart.lines.length, 2, "same shop reconfigures instead of stacking");
assert.equal(cart.lines.find((l) => l.booksId === shopA).quotaGb, 12);
assert.equal(cart.lines.find((l) => l.booksId === shopB).quotaGb, 20);

const supportOnA = mergeShopCartLine(cart.lines, {
  offer: "support_only",
  booksId: shopA,
  priceInrPaise: 300_000,
});
assert.equal(supportOnA.ok, false);
assert.equal(supportOnA.reason, "support_included");
const supportOnC = mergeShopCartLine(cart.lines, {
  offer: "support_only",
  booksId: "cccccccc-dddd-4eee-8fff-000000000000",
  priceInrPaise: 300_000,
});
assert.equal(supportOnC.ok, true);
assert.equal(supportOnC.lines.length, 3);

// --- A books id is one shop in any letter case (W-1) ---------------------
const shopC = "cccccccc-dddd-4eee-8fff-000000000000";
const shopAUpper = shopA.toUpperCase();
assert.equal(normalizeBooksId(`  ${shopAUpper}\n`), shopA);
assert.equal(normalizeBooksId(null), "");
assert.equal(normalizeBooksId(undefined), "");
assert.equal(isBooksId(shopAUpper), true);
assert.equal(validBooksId(` ${shopAUpper} `), shopA);
assert.equal(validBooksId("aaaaaaaa"), "");
assert.equal(validBooksId(shopA.replace(/-/g, "")), "", "only the hyphenated form is a books id here");
{
  let c = mergeShopCartLine([], {
    offer: "live_cloud",
    booksId: shopA,
    quotaGb: 10,
    speedMbps: 2.5,
    priceInrPaise: 900_000,
  });
  c = mergeShopCartLine(c.lines, {
    offer: "live_cloud",
    booksId: ` ${shopAUpper} `,
    quotaGb: 20,
    speedMbps: 3,
    priceInrPaise: 1_230_000,
  });
  assert.equal(c.lines.length, 1, "the same shop in another letter case is the same line");
  assert.equal(c.lines[0].booksId, shopA, "ids are stored normalised");
  assert.equal(c.lines[0].quotaGb, 20);
  const s = mergeShopCartLine(c.lines, {
    offer: "support_only",
    booksId: shopAUpper,
    priceInrPaise: 300_000,
  });
  assert.equal(s.reason, "support_included", "support for a shop with live cloud, typed in capitals");
  // A line an older page stored in capitals is still that shop.
  const old = [{ offer: "support_only", booksId: shopAUpper, priceInrPaise: 300_000 }];
  const live = mergeShopCartLine(old, {
    offer: "live_cloud",
    booksId: shopA,
    quotaGb: 10,
    speedMbps: 2.5,
    priceInrPaise: 900_000,
  });
  assert.deepEqual(live.lines.map((l) => l.offer), ["live_cloud"]);
}

// --- Unscoped support (no shop) ------------------------------------------
{
  const one = mergeShopCartLine([], { offer: "support_only", priceInrPaise: 300_000 });
  assert.equal(one.ok, true);
  assert.deepEqual(one.lines, [{ offer: "support_only", priceInrPaise: 300_000 }]);
  const again = mergeShopCartLine(one.lines, { offer: "support_only", priceInrPaise: 300_000 });
  assert.equal(again.lines.length, 1, "at most one support line without a shop");
  const refused = mergeShopCartLine(cart.lines, { offer: "support_only", priceInrPaise: 300_000 });
  assert.equal(refused.reason, "support_included");
  const withLive = mergeShopCartLine(one.lines, {
    offer: "live_cloud",
    booksId: shopA,
    quotaGb: 10,
    speedMbps: 2.5,
    priceInrPaise: 900_000,
  });
  assert.deepEqual(withLive.lines.map((l) => l.offer), ["live_cloud"]);
}

// --- Snapping: the sliders and the account page share it (W-8) ------------
// A site's sliders stop at its own maxima (Khaynjo: 500 GB, 50 Mbps).
const SLIDER_PRICING = { ...PRICING, maxQuotaGb: 500, maxSpeedMbps: 50 };
assert.equal(snapSpeedMbps(2.7), 2.5, "a hand-made mbps=2.7 becomes a step the cloud accepts");
assert.equal(snapSpeedMbps("2.7"), 2.5);
assert.equal(snapSpeedMbps(2.8), 3);
assert.equal(snapSpeedMbps(3.25), 3.5);
assert.equal(snapSpeedMbps(1), 2.5);
assert.equal(snapSpeedMbps(-4), 2.5);
assert.equal(snapSpeedMbps("fast"), 2.5);
assert.equal(snapSpeedMbps(""), 2.5);
assert.equal(snapSpeedMbps(null), 2.5);
assert.equal(snapSpeedMbps(Infinity), 2.5);
assert.equal(snapSpeedMbps(120), 120, "no maximum unless the page's pricing sets one");
assert.equal(snapSpeedMbps(120, SLIDER_PRICING), 50);
assert.equal(snapQuotaGb(10.4), 10);
assert.equal(snapQuotaGb("12.6"), 13);
assert.equal(snapQuotaGb(3), 10);
assert.equal(snapQuotaGb("many"), 10);
assert.equal(snapQuotaGb(undefined), 10);
assert.equal(snapQuotaGb(9000), 9000);
assert.equal(snapQuotaGb(9000, SLIDER_PRICING), 500);
for (const mbps of [2.5, 3, 7.5, 50]) {
  assert.equal(snapSpeedMbps(mbps, SLIDER_PRICING), mbps, "a slider value stays as it is");
}
for (const gb of [10, 11, 250, 500]) {
  assert.equal(snapQuotaGb(gb, SLIDER_PRICING), gb, "a slider value stays as it is");
}

// --- One cart key, one cart format, for both pages (W-3) ------------------
assert.equal(cartStorageKey("khaynjo"), "kumkaj.cloud.cart.khaynjo.v4");
assert.equal(shopBooksStorageKey("khaynjo"), "kumkaj.cloud.shop.books.khaynjo");
assert.notEqual(cartStorageKey("khaynjo"), shopBooksStorageKey("khaynjo"));

// --- The stored cart is validated when read (W-5) -------------------------
const liveA = { offer: "live_cloud", booksId: shopA, quotaGb: 20, speedMbps: 3, priceInrPaise: 1_230_000 };
const liveB = { offer: "live_cloud", booksId: shopB, quotaGb: 10, speedMbps: 2.5, priceInrPaise: 900_000 };
const supportC = { offer: "support_only", booksId: shopC, priceInrPaise: 300_000 };
const supportAny = { offer: "support_only", priceInrPaise: 300_000 };
assert.deepEqual(parseStoredCart(null), []);
assert.deepEqual(parseStoredCart(""), []);
assert.deepEqual(parseStoredCart("not json"), []);
assert.deepEqual(parseStoredCart("{}"), []);
assert.deepEqual(parseStoredCart('"text"'), []);
assert.deepEqual(parseStoredCart("[null]"), [], "a stored [null] is an empty cart, not a crash");
assert.deepEqual(
  parseStoredCart(
    JSON.stringify([
      null,
      7,
      "line",
      [liveA],
      { offer: "steady", priceInrPaise: 600_000 },
      { offer: "custom", priceInrPaise: null },
      { ...liveA, quotaGb: "<img src=x onerror=alert(1)>" },
      { ...liveA, speedMbps: "3" },
      { ...liveA, quotaGb: 0 },
      { ...liveA, priceInrPaise: "9000" },
      { ...liveA, priceInrPaise: -1 },
      { ...liveA, booksId: "x" },
      { ...liveA, booksId: 12 },
      { offer: "live_cloud", quotaGb: 10, speedMbps: 2.5, priceInrPaise: 900_000 },
      { offer: "support_only", booksId: "half-an-id", priceInrPaise: 300_000 },
      { offer: "support_only" },
    ])
  ),
  [],
  "unknown offers, numbers that are not numbers, bad ids and non-objects are dropped"
);
assert.deepEqual(
  parseStoredCart(JSON.stringify([liveA, liveB, supportC, supportAny])),
  [liveA, liveB, supportC, supportAny],
  "a cart the page wrote comes back as it was"
);
assert.deepEqual(
  parseStoredCart(JSON.stringify([{ ...liveA, booksId: shopAUpper, extra: "<b>" }])),
  [liveA],
  "ids come back normalised; fields the cart does not have are left behind"
);
assert.deepEqual(
  parseStoredCart(JSON.stringify([{ ...liveA, booksId: shopAUpper, quotaGb: 10 }, liveB, liveA])),
  [liveB, liveA],
  "two stored lines for one shop: the later one stays"
);
assert.deepEqual(
  parseStoredCart(JSON.stringify([{ ...supportAny, booksId: "" }, { ...supportAny, booksId: null }])),
  [supportAny]
);
assert.deepEqual(cleanCartLines("nope"), []);
assert.deepEqual(parseStoredCart(serializeCart([liveA, null, supportAny])), [liveA, supportAny]);

// --- A line is its offer and its shop (W-3, W-4) --------------------------
assert.equal(cartLineKey(liveA), cartLineKey({ offer: "live_cloud", booksId: shopAUpper }));
assert.notEqual(cartLineKey(liveA), cartLineKey(liveB));
assert.notEqual(cartLineKey(liveA), cartLineKey({ offer: "support_only", booksId: shopA }));
assert.equal(cartLineKey(supportAny), cartLineKey({ offer: "support_only", booksId: "" }));
assert.notEqual(cartLineKey(supportAny), cartLineKey(supportC));
assert.equal(cartLineKey(null), "");
const three = [liveA, liveB, supportC];
// Remove acts on the line, not on a row number: another tab already removed
// A and B, this tab still shows three rows and presses Remove on C, then on A.
assert.deepEqual(removeCartLine([supportC], supportC), [], "the line itself goes");
assert.deepEqual(removeCartLine([supportC], liveA), [supportC], "a line that is gone removes nothing");
assert.deepEqual(removeCartLine(three, liveB), [liveA, supportC]);
assert.deepEqual(removeCartLine(three, { offer: "live_cloud", booksId: shopAUpper }), [liveB, supportC]);
assert.deepEqual(
  removeCartLine(three, { offer: "support_only", booksId: shopA }),
  three,
  "support for shop A is not shop A's live cloud line"
);
assert.deepEqual(removeCartLine([liveA, supportAny], { offer: "support_only", booksId: "" }), [liveA]);
assert.deepEqual(removeCartLine([liveA, supportC], { offer: "support_only" }), [liveA, supportC]);
assert.deepEqual(removeCartLine("[null]", liveA), []);
assert.deepEqual(findCartLine(three, { offer: "live_cloud", booksId: shopB }), liveB);
assert.equal(findCartLine(three, { offer: "live_cloud", booksId: shopC }), null);

// --- Checkout pays one line; once paid it leaves the cart (W-3) -----------
assert.deepEqual(lineToPay(three), liveA, "the cart's one control pays the first line");
assert.deepEqual(lineToPay([liveB]), liveB);
assert.deepEqual(lineToPay(three, supportC), supportC, "a line's own control pays that line");
assert.deepEqual(lineToPay(three, { offer: "live_cloud", booksId: shopB.toUpperCase() }), liveB);
assert.equal(lineToPay([liveA], liveB), null, "a row whose line has left the cart pays nothing");
assert.equal(lineToPay([]), null);
{
  // Pay A (the account page removes it), then the one control pays B — not A again.
  const afterA = removeCartLine(three, { offer: "live_cloud", booksId: shopA });
  assert.deepEqual(lineToPay(afterA), liveB);
  const afterB = removeCartLine(afterA, { offer: "live_cloud", booksId: shopB });
  assert.deepEqual(lineToPay(afterB), supportC);
  assert.deepEqual(removeCartLine(afterB, { offer: "support_only", booksId: shopC }), []);
}

// --- Shop → account: the address and the body sent (W-3, W-8) -------------
assert.deepEqual(CHECKOUT_PARAMS, ["checkout", "gb", "mbps", "books"]);
assert.deepEqual(checkoutParamsForLine(liveA), [
  ["checkout", "live_cloud"],
  ["gb", "20"],
  ["mbps", "3"],
  ["books", shopA],
]);
assert.deepEqual(checkoutParamsForLine(supportC), [
  ["checkout", "support_only"],
  ["books", shopC],
]);
assert.deepEqual(checkoutParamsForLine(supportAny), [["checkout", "support_only"]]);
for (const line of [liveA, liveB, supportC, supportAny]) {
  const search = `?${new URLSearchParams(checkoutParamsForLine(line))}`;
  const asked = checkoutRequestFromSearch(search);
  assert.equal(
    cartLineKey(asked),
    cartLineKey(line),
    "what the account page is asked to pay is the cart line that was pressed"
  );
  for (const name of new URLSearchParams(search).keys()) {
    assert.ok(CHECKOUT_PARAMS.includes(name), `${name} is taken out of the address again`);
  }
}
assert.equal(checkoutRequestFromSearch(""), null);
assert.equal(checkoutRequestFromSearch("?next=/shop"), null);
assert.equal(checkoutRequestFromSearch("?checkout=custom"), null, "only what the site sells");
assert.equal(checkoutRequestFromSearch("?checkout=steady"), null);
assert.deepEqual(checkoutRequestFromSearch(`?checkout=LIVE_CLOUD&gb=20&mbps=3&books=${shopAUpper}`), {
  offer: "live_cloud",
  booksId: shopA,
  quotaGb: 20,
  speedMbps: 3,
});
assert.deepEqual(checkoutRequestFromSearch("?checkout=live_cloud"), {
  offer: "live_cloud",
  booksId: "",
  quotaGb: 10,
  speedMbps: 2.5,
});
assert.deepEqual(checkoutRequestFromSearch("?checkout=support_only"), {
  offer: "support_only",
  booksId: "",
});
{
  const handMade = checkoutRequestFromSearch(`?checkout=live_cloud&gb=10.6&mbps=2.7&books=${shopA}`);
  assert.equal(handMade.speedMbps, 2.5);
  assert.equal(handMade.quotaGb, 11);
  assert.deepEqual(checkoutPayload(handMade, "paddle"), {
    plan_id: "live_cloud",
    provider: "paddle",
    quota_gb: 11,
    speed_mbps: 2.5,
    books_id: shopA,
  });
}
assert.deepEqual(
  checkoutPayload({ offer: "live_cloud", quotaGb: "x", speedMbps: 2.7, booksId: ` ${shopAUpper} ` }, "mock"),
  { plan_id: "live_cloud", provider: "mock", quota_gb: 10, speed_mbps: 2.5, books_id: shopA }
);
assert.ok(Number.isInteger(checkoutPayload({ offer: "live_cloud", quotaGb: 12.5 }, "paddle").quota_gb));
// A cloud that knows nothing of shops gets no field it did not have before.
assert.deepEqual(checkoutPayload({ offer: "support_only" }, "paddle"), {
  plan_id: "support_only",
  provider: "paddle",
});
assert.deepEqual(checkoutPayload({ offer: "live_cloud", quotaGb: 10, speedMbps: 2.5 }, "paddle"), {
  plan_id: "live_cloud",
  provider: "paddle",
  quota_gb: 10,
  speed_mbps: 2.5,
});
assert.deepEqual(checkoutPayload({ offer: "support_only", booksId: shopC }, "paddle"), {
  plan_id: "support_only",
  provider: "paddle",
  books_id: shopC,
});

// --- The request leaves the address once the cloud has answered (W-7) -----
for (const status of [200, 201, 400, 403, 404, 409, 422]) {
  assert.equal(checkoutAnswerSettles(status), true, `HTTP ${status}: started or refused`);
}
for (const status of [0, 401, 408, 429, 500, 502, 503, NaN, undefined]) {
  assert.equal(checkoutAnswerSettles(status), false, `HTTP ${status}: a reload asks again`);
}
assert.equal(
  addressWithout(`https://khaynjo.com/account?checkout=live_cloud&gb=20&mbps=3&books=${shopA}`, CHECKOUT_PARAMS),
  "/account"
);
assert.equal(
  addressWithout("https://khaynjo.com/account?lang=hi&checkout=support_only#auth=AB", CHECKOUT_PARAMS),
  "/account?lang=hi#auth=AB"
);
assert.equal(addressWithout("/account", CHECKOUT_PARAMS), "/account");

// --- /shop?books=<id>, as the app opens it (W-2) --------------------------
assert.equal(booksIdFromSearch(`?books=${shopA}`), shopA);
assert.equal(booksIdFromSearch(`?books=${shopAUpper}`), shopA);
assert.equal(booksIdFromSearch(`?lang=hi&books=%20${shopA}%20`), shopA);
assert.equal(booksIdFromSearch("?books=aaaaaaaa"), "", "not a whole id: ignored");
assert.equal(booksIdFromSearch('?books="><script>'), "");
assert.equal(booksIdFromSearch("?books="), "");
assert.equal(booksIdFromSearch(""), "");
assert.equal(booksIdAtOpen(`?books=${shopB}`, shopA), shopB, "the address wins over the id kept for the tab");
assert.equal(booksIdAtOpen("", shopAUpper), shopA, "a reload keeps the id");
assert.equal(booksIdAtOpen("?books=nope", shopA), shopA, "a bad id in the address is ignored");
assert.equal(booksIdAtOpen("", "<b>"), "", "what the tab kept is checked too");
assert.equal(booksIdAtOpen("", null), "");
assert.equal(booksIdToKeep(` ${shopAUpper} `), shopA, "a typed id is kept, normalised");
assert.equal(booksIdToKeep(""), "", "an emptied field is forgotten");
assert.equal(booksIdToKeep("   "), "");
assert.equal(booksIdToKeep("aaaaaaaa-bbbb"), null, "a half-typed id changes nothing");
assert.equal(addressWithout(`https://khaynjo.com/shop?books=${shopA}`, ["books"]), "/shop");
assert.equal(
  addressWithout(`https://khaynjo.com/shop?lang=hi&books=${shopA}#auth=AB`, ["books"]),
  "/shop?lang=hi#auth=AB"
);

console.log("catalog.test.mjs OK");
