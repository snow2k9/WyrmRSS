import { useEffect, type RefObject } from "react";
import type { PostId } from "../types/PostId";

// Adds post-reader-image--wide to images at least as wide as the container.
// Runs again per post, since each post renders a new container.
export function useWideImages(ref: RefObject<HTMLElement | null>, postId: PostId | undefined) {
  useEffect(() => {
    const container = ref.current;
    if (!container) return;

    const mark = (img: HTMLImageElement) => {
      img.classList.toggle("post-reader-image--wide", img.naturalWidth >= container.clientWidth);
    };

    // load doesn't bubble, so listen in the capture phase.
    const onLoad = (e: Event) => {
      if (e.target instanceof HTMLImageElement) mark(e.target);
    };

    container.querySelectorAll("img").forEach((img) => {
      if (img.complete) mark(img);
    });
    container.addEventListener("load", onLoad, true);
    return () => container.removeEventListener("load", onLoad, true);
  }, [ref, postId]);
}
