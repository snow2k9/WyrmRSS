import { useMemo, type Ref } from "react";
import { isTauri } from "@tauri-apps/api/core";
import DOMPurify from "dompurify";

interface Props {
  html: string;
  className?: string;
  ref?: Ref<HTMLDivElement>;
}

// Some feeds (e.g. WordPress sites like nasa.gov) ship their page chrome:
// icon SVGs, breadcrumbs, menu buttons. Drop those along with their contents.
const PAGE_CHROME = ["svg", "nav", "button", "form", "input"];

// Open links in a new tab like "Open original", so Wyrm stays open underneath.
// The desktop app has its own handler.
if (!isTauri()) {
  DOMPurify.addHook("afterSanitizeAttributes", (node) => {
    if (node.tagName === "A" && node.hasAttribute("href")) {
      node.setAttribute("target", "_blank");
      node.setAttribute("rel", "noopener noreferrer");
    }
  });
}

// Feed content is untrusted, so sanitize it before injecting. This is the only
// place in the app allowed to use dangerouslySetInnerHTML.
export function SanitizedHtml({ html, className, ref }: Props) {
  const clean = useMemo(
    () =>
      DOMPurify.sanitize(html, {
        FORBID_TAGS: PAGE_CHROME,
        ADD_FORBID_CONTENTS: PAGE_CHROME,
        // Inline styles assume the source site's layout. target="_blank"
        // bypasses the desktop link handler.
        FORBID_ATTR: isTauri() ? ["style", "target"] : ["style"],
      }),
    [html],
  );
  return <div ref={ref} className={className} dangerouslySetInnerHTML={{ __html: clean }} />;
}
