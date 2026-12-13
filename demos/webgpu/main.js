import init, {Browser} from "./pkg/zest_browser.js";
const canvas = document.querySelector("canvas");
const editor = document.querySelector("input");
const status = document.querySelector("output");
const motion = matchMedia("(prefers-reduced-motion: reduce)");
const error = e => { console.error(e); status.textContent = String(e); };
try {
  if (!navigator.gpu) throw new Error("WebGPU is unavailable. Open this app on localhost or HTTPS in a browser with WebGPU enabled.");
  await init();
  const app = await Browser.open(canvas);
  let raf = 0, timer = 0, notice = 0;
  let composing = false;
  status.textContent = "";
  if (new URLSearchParams(location.search).get("theme") === "system") {
    document.documentElement.dataset.native = "";
    const scheme = matchMedia("(prefers-color-scheme: dark)");
    const contrast = matchMedia("(forced-colors: active)");
    function applySystemColors() {
      // Resolve CSS system colors in this document's active color scheme.
      const probe = document.createElement("span");
      probe.hidden = true;
      document.body.append(probe);
      const sample = document.createElement("canvas");
      sample.width = sample.height = 1;
      const ctx = sample.getContext("2d", {willReadFrequently:true});
      const rgb = name => {
        probe.style.color = name;
        ctx.fillStyle = getComputedStyle(probe).color;
        ctx.fillRect(0,0,1,1);
        const [r,g,b] = ctx.getImageData(0,0,1,1).data;
        return (r << 16) | (g << 8) | b;
      };
      const names = ["Canvas","CanvasText","Field","Highlight","HighlightText"];
      if (CSS.supports("color","AccentColor") && CSS.supports("color","AccentColorText")) {
        names.splice(3,2,"AccentColor","AccentColorText");
      }
      const colors = new Uint32Array(names.map(rgb));
      probe.remove();
      app.system_theme(scheme.matches, colors);
      redraw();
    }
    scheme.addEventListener("change", applySystemColors);
    contrast.addEventListener("change", applySystemColors);
    applySystemColors();
  }
  function commitEditor() {
    if (editor.hidden || composing) return;
    const a = editor.selectionStart, b = editor.selectionEnd;
    const backwards = editor.selectionDirection === "backward";
    app.edit(editor.value, backwards ? b : a, backwards ? a : b);
    redraw();
  }
  function syncEditor() {
    const field = app.editor();
    if (!field) {
      if (document.activeElement === editor) canvas.focus({preventScroll:true});
      editor.hidden = true;
      composing = false;
      return;
    }
    try {
      const {x,y,width,height,name,text,start,end} = field;
      editor.style.left = x+"px";
      editor.style.top = y+"px";
      editor.style.height = height+"px";
      editor.style.width = width+"px";
      editor.setAttribute("aria-label", name);
      if (editor.hidden) {
        editor.hidden = false;
        editor.focus({preventScroll:true});
      }
      if (!composing) {
        if (editor.value !== text) editor.value = text;
        const a = Math.min(start,end), b = Math.max(start,end);
        if (editor.selectionStart !== a || editor.selectionEnd !== b)
          editor.setSelectionRange(a,b,start>end ? "backward" : "forward");
      }
    } finally { field.free(); }
  }
  editor.addEventListener("compositionstart", () => {composing = true;});
  editor.addEventListener("compositionend", () => {composing = false; commitEditor();});
  editor.addEventListener("input", commitEditor);
  editor.addEventListener("select", commitEditor);
  editor.addEventListener("keyup", e => {
    if (!["Tab","Enter","Escape"].includes(e.key)) commitEditor();
  });
  editor.addEventListener("pointerup", commitEditor);
  editor.addEventListener("keydown", e => {
    if (composing || !["Tab","Enter","Escape","F12"].includes(e.key)) return;
    e.preventDefault();
    commitEditor();
    app.key(e.key,true,e.shiftKey,e.ctrlKey||e.metaKey,e.repeat);
    app.key(e.key,false,e.shiftKey,e.ctrlKey||e.metaKey,false);
    redraw();
  });
  function redraw() {
    clearTimeout(timer);
    if (!raf) raf = requestAnimationFrame(draw);
  }
  function draw(ms) {
    raf = 0;
    const ratio = Math.min(devicePixelRatio, 8192 / Math.max(innerWidth, innerHeight));
    const w = Math.max(1, Math.round(innerWidth * ratio));
    const h = Math.max(1, Math.round(innerHeight * ratio));
    if (canvas.width !== w || canvas.height !== h) {
      canvas.width = w; canvas.height = h;
    }
    try {
      const delay = app.draw(w, h, ratio, ms, motion.matches);
      canvas.style.cursor = app.cursor();
      syncEditor();
      const copy = app.clipboard();
      if (copy) navigator.clipboard.writeText(copy).then(() => {
        status.textContent = "CSS colors copied";
        clearTimeout(notice);
        notice = setTimeout(() => { status.textContent = ""; }, 1600);
      }).catch(error);
      if (delay >= 0) timer = setTimeout(redraw, delay);
    } catch (e) { error(e); }
  }
  for (const kind of ["pointermove","pointerdown","pointerup","pointerleave","pointercancel"]) {
    canvas.addEventListener(kind, e => {
      if (kind==="pointerdown" && e.button!==0) return;
      if (kind==="pointerdown") {
        commitEditor();
        canvas.focus({preventScroll:true});
        canvas.setPointerCapture(e.pointerId);
      }
      if (e.pointerType === "touch") {
        app.touch(e.pointerId,kind,e.clientX,e.clientY);
        if (kind==="pointerup") syncEditor();
      } else if (e.isPrimary) app.pointer(kind,e.clientX,e.clientY);
      redraw();
    });
  }
  canvas.addEventListener("wheel",e=>{
    e.preventDefault();
    const factor = [1,16,innerHeight][e.deltaMode] || 1;
    app.wheel(e.clientX,e.clientY,e.deltaX*factor,e.deltaY*factor); redraw();
  },{passive:false});
  for (const kind of ["keydown","keyup"]) {
    canvas.addEventListener(kind,e=>{
      if (e.isComposing) return;
      const down = kind==="keydown", cmd=e.ctrlKey||e.metaKey;
      if (app.key(e.key,down,e.shiftKey,cmd,e.repeat)) e.preventDefault();
      else if (down && !cmd && !e.altKey && [...e.key].length===1) { app.text(e.key); e.preventDefault(); }
      redraw();
    });
  }
  canvas.addEventListener("paste",e=>{app.text(e.clipboardData.getData("text/plain")); e.preventDefault(); redraw();});
  canvas.addEventListener("compositionend",e=>{app.text(e.data);redraw();});
  addEventListener("blur",()=>{app.focus(false);redraw();});
  addEventListener("focus",()=>{app.focus(true);redraw();});
  addEventListener("resize",redraw);
  motion.addEventListener("change",redraw);
  canvas.focus();
  redraw();
} catch(e) {error(e);}
