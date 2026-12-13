import { createMemo, createSignal, observe, onCleanup, root, untrack, type Accessor } from "./signals";
export { createEffect, createMemo, createSignal, on, onCleanup, onMount, type Accessor, type Setter } from "./signals";
export type { JSX } from "./jsx-runtime";

type Props = Record<string, any>;
type Component = (props: Props) => unknown;
type List = { reconcile(keys: Uint32Array): Int32Array, free(): void };
type Host = { zestElement(tag: string, svg: boolean): Element, ZestList: new () => List };
let host: Host;
const svg = new Set("svg g path circle ellipse line rect polygon polyline defs clipPath linearGradient stop text tspan use".split(" "));

export function render(wasm: Host, view: Accessor<unknown>, mount: Element) {
  host = wasm;
  const app = root(() => insert(mount, view(), null));
  return () => { app.dispose(); mount.replaceChildren(); };
}

function property(el: Element, name: string, value: any) {
  if (name === "style" && typeof value === "object") {
    const style = (el as HTMLElement).style;
    style.cssText = "";
    for (const key in value) style.setProperty(key, value[key]);
  } else if (name === "value" || name === "checked" || name === "selected" || name === "indeterminate") {
    if (Reflect.get(el, name) !== value) Reflect.set(el, name, value ?? "");
  } else if (value == null || (value === false && !name.includes("-") && name !== "draggable")) {
    el.removeAttribute(name);
  } else el.setAttribute(name, String(value));
}

function attributes(el: Element, props: Props) {
  if ("class" in props || "classList" in props) observe(() => {
    const list = props.classList ?? {};
    const classes = Object.keys(list).filter(k => list[k]);
    if (props.class) classes.unshift(props.class);
    el.setAttribute("class", classes.join(" "));
  });
  for (const key of Object.keys(props)) {
    if (key === "class" || key === "classList") continue;
    if (key === "ref") props.ref(el);
    else if (/^on[A-Z]/.test(key)) {
      el.addEventListener(key.slice(2).toLowerCase(), e => props[key]?.(e));
    } else if (Object.getOwnPropertyDescriptor(props, key)?.get) {
      observe(() => property(el, key, props[key]));
    } else property(el, key, props[key]);
  }
}

export function element(tag: string | Component, parts: Props[], ...children: unknown[]) {
  return untrack(() => {
    const props: Props = {};
    for (const part of parts) {
      if (part) Object.defineProperties(props, Object.getOwnPropertyDescriptors(part));
    }
    if (typeof tag === "function") {
      if (children.length) Object.defineProperty(props, "children", { get() {
        const child = children[0];
        if (children.length > 1) return children;
        return typeof child === "function" ? child() : child;
      }});
      return tag(props);
    }
    const el = host.zestElement(tag, svg.has(tag));
    for (const child of children) insert(el, child, null);
    attributes(el, props);
    return el;
  });
}

function range(parent: Node, before: Node | null) {
  const start = parent.insertBefore(document.createTextNode(""), before);
  const end = parent.insertBefore(document.createTextNode(""), before);
  const clear = () => {
    while (start.nextSibling && start.nextSibling !== end) start.nextSibling.remove();
  };
  return { start, end, clear };
}

function insert(parent: Node, value: unknown, before: Node | null) {
  if (value == null || typeof value === "boolean") return;
  if (Array.isArray(value)) {
    for (const child of value) insert(parent, child, before);
  } else if (typeof value === "function") {
    const { clear, end } = range(parent, before);
    observe(() => {
      const current = value();
      clear();
      untrack(() => insert(parent, current, end));
    });
  } else if (value instanceof Collection) value.mount(parent, before);
  else parent.insertBefore(value instanceof Node ? value : document.createTextNode(String(value)), before);
}

type Row = { start: Text, end: Text, change: (item: unknown, i: number) => void, dispose: () => void };
function move(row: Row, parent: Node, before: Node) {
  if (row.end.nextSibling === before) return;
  let node: Node | null = row.start;
  while (node) {
    const next: Node | null = node.nextSibling;
    parent.insertBefore(node, before);
    if (node === row.end) break;
    node = next;
  }
}

class Collection {
  constructor(readonly props: Props, readonly indexed: boolean) {}
  mount(parent: Node, before: Node | null) {
    const {start, end} = range(parent, before);
    const scene = new host.ZestList();
    let rows: Row[] = [];
    let keys = new Map<unknown, number[]>();
    let serial = 0;
    onCleanup(() => { for (const row of rows) row.dispose(); scene.free(); });
    observe(() => {
      const items: readonly unknown[] = this.props.each ?? [];
      const map = new Map<unknown, number[]>();
      const ids = Uint32Array.from(items, (item, i) => {
        const key = this.indexed ? i : item;
        const group = map.get(key) ?? [];
        const id = keys.get(key)?.[group.length] ?? ++serial;
        group.push(id);
        map.set(key, group);
        return id;
      });
      keys = map;
      const order = scene.reconcile(ids);
      const keep = new Set(order);
      rows.forEach((row, i) => { if (!keep.has(i)) row.dispose(); });
      rows = items.map((item, i) => {
        const row = rows[order[i]];
        if (!row) return this.row(parent, end, item, i);
        row.change(item, i);
        return row;
      });
      let cursor: Node = end;
      for (let i = rows.length - 1; i >= 0; --i) {
        move(rows[i], parent, cursor);
        cursor = rows[i].start;
      }
      if (!items.length) insert(parent, this.props.fallback, end);
      if (!items.length) onCleanup(() => {
        while (end.previousSibling && end.previousSibling !== start) end.previousSibling.remove();
      });
    });
  }
  row(parent: Node, before: Node, item: unknown, index: number): Row {
    const { start, end, clear } = range(parent, before);
    const [get, set] = createSignal(this.indexed ? item : index);
    const view = root(() => {
      const render = this.props.children;
      insert(parent, this.indexed ? render(get, index) : render(item, get), end);
    });
    return { start, end,
      change: (v, i) => set(() => this.indexed ? v : i),
      dispose: () => { view.dispose(); clear(); start.remove(); end.remove(); }
    };
  }
}

type Each<T, C> = { each: readonly T[] | undefined | null, fallback?: unknown, children: C };
export function For<T extends readonly unknown[]>(p: { each: T | null | undefined, fallback?: unknown, children: (item: T[number], index: Accessor<number>) => unknown }) {
  return new Collection(p, false);
}
export function Index<T>(p: Each<T, (item: Accessor<T>, index: number) => unknown>) {
  return new Collection(p, true);
}
type Branch<T> = { when: T, children: JSXChild | ((value: Accessor<Exclude<T, false | null | undefined>>) => unknown), fallback?: unknown };
type JSXChild = import("./jsx-runtime").JSX.Element;
function branch(p: Props) {
  const child = p.children;
  return typeof child === "function" ? child(() => p.when) : child;
}
export function Show<T>(p: Branch<T>) {
  const active = createMemo(() => !!p.when);
  return [() => active() ? untrack(() => branch(p)) : untrack(() => p.fallback)];
}
export function Match<T>(p: Branch<T>) { return p; }
export function Switch(p: Props) {
  const choices: Props[] = [p.children].flat().map(c => typeof c === "function" ? c() : c);
  const selected = createMemo(() => choices.find(c => c.when));
  return [() => {
    const match = selected();
    return untrack(() => match ? branch(match) : p.fallback);
  }];
}
export function Dynamic(p: Props) {
  return [() => element(p.component, [p])];
}
export function Portal(p: Props) {
  const container = host.zestElement("div", false);
  (p.mount ?? document.body).appendChild(container);
  insert(container, p.children, null);
  onCleanup(() => container.remove());
  return null;
}

// Для экспорта в браузере достаточно временной ссылки без видимого элемента.
export function downloadBlob(blob: Blob, fileName: string) {
  const link = host.zestElement("a", false) as HTMLAnchorElement;
  const url = URL.createObjectURL(blob);
  try {
    link.download = fileName;
    link.href = url;
    link.hidden = true;
    document.body.append(link);
    link.click();
  } finally {
    link.remove();
    window.setTimeout(() => URL.revokeObjectURL(url), 1_000);
  }
}
