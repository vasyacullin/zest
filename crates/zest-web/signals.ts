export type Accessor<T> = () => T;
export type Setter<T> = (value: T | ((previous: T) => T)) => T;
type Cleanup = () => void;
type Scope = { children: Set<Scope>, cleanup: Cleanup[], dead: boolean };
type Observer = Scope & { sources: Set<Set<Observer>>, run: Cleanup, derived: boolean };
type Options<T> = { equals?: false | ((a: T, b: T) => boolean) };

let owner: Scope | undefined;
let listener: Observer | undefined;
const derived = new Set<Observer>();
const pending = new Set<Observer>();
let flushing = false;

function clear(scope: Scope) {
  for (const child of scope.children) dispose(child);
  scope.children.clear();
  for (const cleanup of scope.cleanup.splice(0).reverse()) cleanup();
}

function dispose(scope: Scope) {
  scope.dead = true;
  if ("sources" in scope) disconnect(scope as Observer);
  clear(scope);
}

function disconnect(observer: Observer) {
  for (const source of observer.sources) source.delete(observer);
  observer.sources.clear();
  derived.delete(observer);
  pending.delete(observer);
}

function within<T>(scope: Scope | undefined, track: Observer | undefined, f: Accessor<T>) {
  const old = owner, prev = listener;
  owner = scope;
  listener = track;
  try { return f(); }
  finally { owner = old; listener = prev; }
}

export function untrack<T>(f: Accessor<T>) { return within(owner, undefined, f); }

export function root<T>(f: Accessor<T>) {
  const scope: Scope = { children: new Set(), cleanup: [], dead: false };
  return { value: within(scope, undefined, f), dispose: () => dispose(scope) };
}

export function onCleanup(f: Cleanup) { owner?.cleanup.push(f); }
export function onMount(f: Cleanup) {
  const scope = owner;
  queueMicrotask(() => { if (!scope?.dead) within(scope, undefined, f); });
}

function flush() {
  if (flushing || listener) return;
  flushing = true;
  try {
    while (derived.size || pending.size) {
      const queue = derived.size ? derived : pending;
      const op = queue.values().next().value!;
      queue.delete(op);
      if (!op.dead) op.run();
    }
  } finally { flushing = false; }
}

export function createSignal<T>(): [Accessor<T | undefined>, Setter<T | undefined> & (() => undefined)];
export function createSignal<T>(initial: T, options?: Options<T>): [Accessor<T>, Setter<T>];
export function createSignal<T>(initial?: T, options?: Options<T>) {
  const subscribers = new Set<Observer>();
  let value = initial as T;
  const read = () => {
    if (listener) {
      subscribers.add(listener);
      listener.sources.add(subscribers);
    }
    return value;
  };
  const write: Setter<T> = next => {
    const v = typeof next === "function" ? (next as (old: T) => T)(value) : next;
    const equals = options?.equals ?? Object.is;
    if (!equals || !equals(value, v)) {
      value = v;
      for (const op of subscribers) (op.derived ? derived : pending).add(op);
      flush();
    }
    return v;
  };
  return [read, write] as [Accessor<T>, Setter<T>];
}

export function observe(f: Cleanup, memo = false, deferred = false) {
  const op: Observer = {
    children: new Set(), cleanup: [], dead: false, sources: new Set(), derived: memo,
    run() {
      disconnect(op);
      clear(op);
      within(op, op, f);
    }
  };
  owner?.children.add(op);
  if (deferred) onMount(() => { if (!op.dead) op.run(); flush(); });
  else { op.run(); flush(); }
}

export function createEffect(f: Cleanup) { observe(f, false, true); }

export function createMemo<T>(f: () => T, _initial?: T, options?: Options<T>): Accessor<T> {
  let signal: [Accessor<T>, Setter<T>] | undefined;
  observe(() => {
    const next = f();
    if (!signal) signal = createSignal(next, options);
    else signal[1](() => next);
  }, true);
  return signal![0];
}

export function on<T>(source: Accessor<T>, run: (v: T) => unknown, options?: {defer?: boolean}) {
  let defer = options?.defer;
  return () => {
    const value = source();
    if (!defer) untrack(() => run(value));
    defer = false;
  };
}
