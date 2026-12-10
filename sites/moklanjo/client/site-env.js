// Which services this page uses (rule: sites/_shared/client/dev-mode.js). A page on this site's
// own production hosts below uses only production; any other host — this machine, the LAN,
// anything unexpected — is a local page and uses only this site's local stack, never production.
// A new production domain must be added to SITE.productionHosts. Ports must match scripts/dev-stack.sh (moklanjo).
import { authEmulatorOrigin, cloudApiBase, isLocalPage } from "../../_shared/client/dev-mode.js";

export const SITE = { productionHosts: ["moklanjo.com", "www.moklanjo.com"], firebaseProject: "moklanjo-com" };
export const LOCAL_DEV = isLocalPage(SITE);
export const AUTH_EMULATOR = authEmulatorOrigin(SITE, 9111);
export const CLOUD_API_BASE = cloudApiBase(SITE, "https://api.moklanjo.com", 18081);
