import { useEffect, useLayoutEffect, useRef, useState } from "react";
import type { Detail } from "./Readers";
import { pushHistory, rootHistory } from "./navigation";

export type Route =
  | Detail
  | {
      page:
        | "home"
        | "moments"
        | "understandings"
        | "comparison"
        | "appearance"
        | "schedule"
        | "language"
        | "operations"
        | "settings"
        | "delete";
    }
  | { page: "edit" | "reminder"; id: string };
type Place = { route: Route; key: number };
type Position = { y: number; expanded: number[] };

// History entries hold only a number. Scroll and disclosure state are local to this WebView.
export function useRoute() {
  const [place, set] = useState<Place>({ route: { page: "home" }, key: 0 });
  const places = useRef(new Map<number, Place>());
  const positions = useRef(new Map<number, Position>());
  const sequence = useRef(0);
  const active = useRef(place);
  const remember = () => {
    const expanded = Array.from(
      document.querySelectorAll("main details"),
    ).flatMap((el, i) => (el.hasAttribute("open") ? [i] : []));
    positions.current.set(active.current.key, { y: window.scrollY, expanded });
  };
  const display = (next: Place) => {
    active.current = next;
    set(next);
  };
  function go(route: Route, replace = false) {
    remember();
    const key = ++sequence.current;
    const next = { key, route };
    places.current.set(key, next);
    if (replace) history.replaceState({ ...history.state, key }, "");
    else history.pushState(pushHistory({ key }, history.state), "");
    display(next);
  }
  useEffect(() => {
    const prev = history.scrollRestoration;
    history.scrollRestoration = "manual";
    history.replaceState(rootHistory({ key: 0 }), "");
    places.current.set(0, active.current);
    const pop = () => {
      remember();
      display(
        places.current.get(history.state?.key) ?? {
          route: { page: "home" },
          key: 0,
        },
      );
    };
    window.addEventListener("popstate", pop);
    return () => {
      history.scrollRestoration = prev;
      window.removeEventListener("popstate", pop);
    };
  }, []);
  useLayoutEffect(() => {
    const saved = positions.current.get(place.key);
    const main = document.querySelector("main");
    main?.focus({ preventScroll: true });
    if (!saved) {
      window.scrollTo(0, 0);
      return;
    }
    // Reader content and precise citations can arrive after a native read.
    const restore = () => {
      main?.querySelectorAll("details").forEach((el, i) => {
        if (saved.expanded.includes(i) && !el.open) el.open = true;
      });
      window.scrollTo(0, saved.y);
    };
    restore();
    const observer = new MutationObserver(restore);
    if (main) observer.observe(main, { childList: true, subtree: true });
    const stop = () => observer.disconnect();
    const timer = setTimeout(stop, 2500);
    const events = ["pointerdown", "wheel", "keydown", "touchstart"];
    events.forEach((e) => window.addEventListener(e, stop));
    return () => {
      stop();
      clearTimeout(timer);
      events.forEach((e) => window.removeEventListener(e, stop));
    };
  }, [place]);
  return {
    route: place.route,
    key: place.key,
    go,
    active,
    back: () =>
      history.state?.__lifeosADepth
        ? history.back()
        : go({ page: "home" }, true),
  };
}
