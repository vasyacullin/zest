type Events<T> = {
  [K in "onClick" | "onDblClick" | "onContextMenu" | "onMouseEnter" | "onMouseDown" |
    "onInput" | "onChange" | "onFocus" | "onFocusOut" | "onBlur" | "onKeyDown" | "onScroll" |
    "onPointerMove" | "onPointerUp" | "onPointerDown" | "onPointerCancel" | "onPointerEnter" |
    "onPointerLeave" | "onLostPointerCapture" | "onDragStart" | "onDragEnd" | "onDragOver" |
    "onDragLeave" | "onDrop" | "onSubmit" | "onWheel"]?:
    (e: HTMLElementEventMap[Lowercase<K extends `on${infer E}` ? E : never>] & { currentTarget: T }) => void;
};
type Tags = HTMLElementTagNameMap & Omit<SVGElementTagNameMap, keyof HTMLElementTagNameMap>;
type Attributes<T> = Events<T> & {
  ref?: T | ((node: T) => void);
  class?: string;
  classList?: Record<string, boolean | null | undefined>;
  children?: unknown;
  [attribute: string]: unknown;
};

export namespace JSX {
  export type Element = Node | string | number | boolean | null | undefined | object;
  export type ElementType = keyof Tags | ((props: any) => unknown);
  export interface ElementChildrenAttribute { children: unknown }
  export type IntrinsicElements = { [K in keyof Tags]: Attributes<Tags[K]> };
}
