package org.zestui;

import android.app.NativeActivity;
import android.content.Context;
import android.graphics.Color;
import android.graphics.drawable.GradientDrawable;
import android.os.Bundle;
import android.text.*;
import android.util.TypedValue;
import android.view.*;
import android.view.accessibility.AccessibilityManager;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.inputmethod.*;
import android.widget.*;
import java.util.*;
import org.json.*;

/**
 * Bind the Zest semantic tree to Android controls. Android owns selection,
 * composition, copy/paste and magnification while an editor is active.
 */
public final class ZestActivity extends NativeActivity {
    private final Map<Long, View> views = new HashMap<>();
    private final Map<Long, double[]> scroll = new HashMap<>();
    private final List<JSONObject> actions = new ArrayList<>();
    private FrameLayout overlay;
    private Editor active;
    private PopupWindow touches;
    private PopupWindow exploration;
    private AccessibilityManager accessibility;
    private final AccessibilityManager.TouchExplorationStateChangeListener listener =
            enabled -> updateExploration();
    private boolean updating;
    private long sequence;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        // NativeActivity normally gives Vulkan the entire decor surface.
        // Delegate its callbacks to a SurfaceView, leaving the decor layer
        // available for platform editor rendering and selection handles.
        getWindow().takeSurface(null);
        SurfaceView surface = new SurfaceView(this);
        surface.getHolder().addCallback(this);
        surface.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        addContentView(surface, new ViewGroup.LayoutParams(-1, -1));
        overlay = new FrameLayout(this);
        overlay.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        addContentView(overlay, new ViewGroup.LayoutParams(-1, -1));
        accessibility = (AccessibilityManager) getSystemService(Context.ACCESSIBILITY_SERVICE);
        accessibility.addTouchExplorationStateChangeListener(listener);
        overlay.addOnLayoutChangeListener(
                (view, l, t, r, b, oldL, oldT, oldR, oldB) -> updateExploration());
    }

    private void updateExploration() {
        if (!accessibility.isTouchExplorationEnabled() || !overlay.isAttachedToWindow()) {
            if (exploration != null) {
                exploration.dismiss();
                exploration = null;
            }
            return;
        }
        if (exploration == null) {
            // Route TalkBack's hover stream around NativeActivity's raw
            // input queue, which consumes hover without dispatching to Views.
            View region = new View(this);
            region.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            region.setOnHoverListener((view, event) -> overlay.dispatchGenericMotionEvent(event));
            region.setOnTouchListener(this::exploreTouch);
            exploration = new PopupWindow(region, overlay.getWidth(), overlay.getHeight(), false);
            exploration.setInputMethodMode(PopupWindow.INPUT_METHOD_NEEDED);
            exploration.setClippingEnabled(false);
            exploration.setAnimationStyle(0);
            exploration.showAtLocation(overlay, Gravity.TOP | Gravity.LEFT, 0, 0);
        } else
            exploration.update(overlay.getWidth(), overlay.getHeight());
    }

    private float lastY;
    private boolean scrolling;

    private boolean exploreTouch(View view, MotionEvent event) {
        if (event.getActionMasked() == MotionEvent.ACTION_DOWN)
            scrolling = false;
        if (event.getPointerCount() > 1) {
            float y = (event.getY(0) + event.getY(1)) * 0.5f;
            if (!scrolling) {
                scrolling = true;
                MotionEvent cancel = MotionEvent.obtain(event);
                cancel.setAction(MotionEvent.ACTION_CANCEL);
                overlay.dispatchTouchEvent(cancel);
                cancel.recycle();
            } else if (event.getActionMasked() == MotionEvent.ACTION_MOVE) {
                float x = event.getX(0);
                for (long id : scroll.keySet()) {
                    View row = views.get(id);
                    if (row != null && x >= row.getLeft() && x < row.getRight() && y >= row.getTop()
                            && y < row.getBottom()) {
                        send(id, "scroll", "", 0, 0,
                                (lastY - y) / getResources().getDisplayMetrics().density);
                        break;
                    }
                }
            }
            lastY = y;
            return true;
        }
        return scrolling || overlay.dispatchTouchEvent(event);
    }

    // NativeActivity's InputQueue consumes motion before regular Views.
    // Limit the extra input window to the current editor. NativeActivity
    // keeps keyboard focus, the IME connection and all other gestures.
    private void positionTouchRegion() {
        Editor editor = active;
        if (editor == null || !editor.isAttachedToWindow())
            return;
        int[] origin = new int[2];
        editor.getLocationInWindow(origin);
        if (touches == null) {
            View region = new View(this);
            region.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
            region.setOnTouchListener(
                    (view, event) -> active != null && active.dispatchTouchEvent(event));
            touches = new PopupWindow(region, editor.getWidth(), editor.getHeight(), false);
            touches.setInputMethodMode(PopupWindow.INPUT_METHOD_NEEDED);
            touches.setClippingEnabled(false);
            touches.setAnimationStyle(0);
            touches.showAtLocation(overlay, Gravity.TOP | Gravity.LEFT, origin[0], origin[1]);
        } else {
            touches.update(origin[0], origin[1], editor.getWidth(), editor.getHeight());
        }
    }

    private void removeTouchRegion() {
        if (touches != null) {
            touches.dismiss();
            touches = null;
        }
    }

    @Override
    protected void onDestroy() {
        removeTouchRegion();
        if (accessibility != null)
            accessibility.removeTouchExplorationStateChangeListener(listener);
        if (exploration != null) {
            exploration.dismiss();
            exploration = null;
        }
        active = null;
        super.onDestroy();
    }

    /**
     * Keep system status icons legible over a full-bleed Zest window.
     * Called only by the opt-in platform appearance path.
     */
    @SuppressWarnings("deprecation") // Guarded fallbacks for Android 8–10 and pre-15 bar colors.
    public void zestSystemBars(boolean dark) {
        runOnUiThread(() -> {
            if (android.os.Build.VERSION.SDK_INT >= 30) {
                WindowInsetsController controller = getWindow().getInsetsController();
                int flags = WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS
                        | WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS;
                if (controller != null)
                    controller.setSystemBarsAppearance(dark ? 0 : flags, flags);
            } else {
                View decor = getWindow().getDecorView();
                int flags = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR
                        | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR;
                int current = decor.getSystemUiVisibility();
                decor.setSystemUiVisibility(dark ? current & ~flags : current | flags);
            }
            if (android.os.Build.VERSION.SDK_INT < 35) {
                int background = dark ? Color.BLACK : Color.WHITE;
                getWindow().setStatusBarColor(background);
                getWindow().setNavigationBarColor(background);
            }
        });
    }

    @Override
    public void onConfigurationChanged(android.content.res.Configuration config) {
        super.onConfigurationChanged(config);
        send(0, "appearance", "", 0, 0, 0);
    }

    private synchronized void send(
            long id, String kind, String text, int start, int end, double value) {
        if (updating)
            return;
        try {
            JSONObject msg = new JSONObject()
                                     .put("id", id)
                                     .put("kind", kind)
                                     .put("text", text)
                                     .put("start", start)
                                     .put("end", end)
                                     .put("value", value);
            if (kind.equals("edit")) {
                sequence++;
                msg.put("seq", sequence);
                if (!actions.isEmpty()) {
                    JSONObject last = actions.get(actions.size() - 1);
                    if (last.optLong("id") == id && "edit".equals(last.optString("kind")))
                        actions.remove(actions.size() - 1);
                }
            }
            actions.add(msg);
        } catch (JSONException e) {
            throw new IllegalStateException(e);
        }
    }
    public synchronized String zestPoll() {
        if (actions.isEmpty())
            return null;
        String json = new JSONArray(actions).toString();
        actions.clear();
        return json;
    }
    public void zestPublish(String json) {
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed() || overlay == null)
                return;
            updating = true;
            try {
                JSONObject frame = new JSONObject(json);
                update(frame.getJSONArray("items"), frame.optLong("seq"));
            } catch (JSONException error) {
                android.util.Log.e("Zest", "Invalid semantic frame", error);
            } finally {
                updating = false;
            }
        });
    }

    private final class Editor extends EditText {
        final long key;
        boolean pending;
        Editor(long id, boolean multiline) {
            super(ZestActivity.this);
            key = id;
            setSingleLine(!multiline);
            addOnLayoutChangeListener((v, l, t, r, b, oldL, oldT, oldR, oldB) -> {
                if (active == this)
                    positionTouchRegion();
            });
            setGravity(Gravity.START | (multiline ? Gravity.TOP : Gravity.CENTER_VERTICAL));
            setImeOptions(multiline
                            ? EditorInfo.IME_FLAG_NO_EXTRACT_UI
                            : EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI);
            setOnEditorActionListener((v, action, event) -> {
                if (multiline)
                    return false;
                publishEdit();
                send(key, "submit", "", 0, 0, 0);
                return true;
            });
        }
        @Override
        protected void onTextChanged(CharSequence s, int start, int before, int count) {
            super.onTextChanged(s, start, before, count);
            changed();
        }
        @Override
        protected void onSelectionChanged(int a, int b) {
            super.onSelectionChanged(a, b);
            changed();
        }
        void changed() {
            if (updating || pending || key == 0)
                return;
            pending = true;
            post(() -> {
                pending = false;
                publishEdit();
            });
        }
        void publishEdit() {
            if (active != this || getSelectionStart() < 0 || getSelectionEnd() < 0)
                return;
            send(key, "edit", getText().toString(), getSelectionStart(), getSelectionEnd(), 0);
        }
    }
    private static int color(JSONArray c) throws JSONException {
        return Color.argb(c.getInt(3), c.getInt(0), c.getInt(1), c.getInt(2));
    }
    private View proxy(long id, String role) {
        View v;
        switch (role) {
            case "Checkbox":
            case "Switch":
            case "Radio":
                CompoundButton check = role.equals("Radio") ? new RadioButton(this)
                        : role.equals("Switch")             ? new Switch(this)
                                                            : new CheckBox(this);
                check.setButtonDrawable(null);
                if (check instanceof Switch) {
                    ((Switch) check).setThumbDrawable(null);
                    ((Switch) check).setTrackDrawable(null);
                }
                v = check;
                break;
            case "Slider":
                SeekBar slider = new SeekBar(this);
                slider.setMax(1000);
                slider.setProgressDrawable(null);
                slider.setThumb(null);
                slider.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
                    public void onStartTrackingTouch(SeekBar bar) {}
                    public void onStopTrackingTouch(SeekBar bar) {}
                    public void onProgressChanged(SeekBar bar, int p, boolean user) {
                        if (user && bar.getTag() instanceof double[]) {
                            double[] r = (double[]) bar.getTag();
                            send(id, "value", "", 0, 0, r[0] + (r[1] - r[0]) * p / 1000.);
                        }
                    }
                });
                v = slider;
                break;
            case "Label":
            case "Heading":
            case "Image":
            case "ProgressBar":
            case "Canvas":
                v = new TextView(this);
                break;
            default:
                v = new Button(this);
        }
        v.setBackground(null);
        v.setElevation(0);
        v.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_YES);
        if (android.os.Build.VERSION.SDK_INT >= 28 && role.equals("Heading"))
            v.setAccessibilityHeading(true);
        if (v instanceof Button)
            v.setOnClickListener(ignored -> send(id, "click", "", 0, 0, 0));
        v.setFocusable(false);
        v.setAccessibilityDelegate(new View.AccessibilityDelegate() {
            @Override
            public void onInitializeAccessibilityNodeInfo(View host, AccessibilityNodeInfo info) {
                super.onInitializeAccessibilityNodeInfo(host, info);
                if (role.equals("TextField")) {
                    info.setClassName(EditText.class.getName());
                    info.setEditable(true);
                } else if (host instanceof CheckBox && Boolean.TRUE.equals(host.getTag())) {
                    // Older APIs expose only a boolean. Announce the mixed state in the label.
                    info.setCheckable(false);
                }
                double[] page = scroll.get(id);
                if (page != null) {
                    info.setScrollable(true);
                    if (page[1] > 0)
                        info.addAction(
                                AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_BACKWARD);
                    if (page[1] < page[2])
                        info.addAction(
                                AccessibilityNodeInfo.AccessibilityAction.ACTION_SCROLL_FORWARD);
                }
            }
            @Override
            public boolean performAccessibilityAction(View host, int action, Bundle args) {
                double[] page = scroll.get(id);
                if (page != null) {
                    boolean next = action == AccessibilityNodeInfo.ACTION_SCROLL_FORWARD
                            && page[1] < page[2];
                    boolean previous =
                            action == AccessibilityNodeInfo.ACTION_SCROLL_BACKWARD && page[1] > 0;
                    if (next || previous) {
                        send(id, "scroll", "", 0, 0, (next ? 0.85 : -0.85) * page[0]);
                        return true;
                    }
                }
                return super.performAccessibilityAction(host, action, args);
            }
        });
        return v;
    }

    private void update(JSONArray items, long ack) throws JSONException {
        Set<Long> live = new HashSet<>();
        scroll.clear();
        Editor next = null;
        InputMethodManager ime =
                (InputMethodManager) getSystemService(Context.INPUT_METHOD_SERVICE);
        for (int i = 0; i < items.length(); i++) {
            JSONObject n = items.getJSONObject(i);
            long id = n.getLong("id");
            String role = n.getString("role");
            JSONArray page = n.optJSONArray("scroll");
            if (page != null && !role.equals("Slider")) {
                scroll.put(
                        id, new double[] {page.getDouble(0), page.getDouble(1), page.getDouble(2)});
            }
            boolean editing = role.equals("TextField") && n.getBoolean("focused");
            live.add(id);
            View view = views.get(id);
            if (view == null || editing != (view instanceof Editor)) {
                if (view != null)
                    overlay.removeView(view);
                view = editing ? new Editor(id, n.getBoolean("multiline")) : proxy(id, role);
                overlay.addView(view);
                views.put(id, view);
            }
            JSONArray r = n.getJSONArray("bounds");
            FrameLayout.LayoutParams lp = new FrameLayout.LayoutParams(
                    Math.max(1, r.getInt(2)), Math.max(1, r.getInt(3)));
            lp.leftMargin = r.getInt(0);
            lp.topMargin = r.getInt(1);
            if (editing) {
                int edge = (int) Math.ceil(3 * getResources().getDisplayMetrics().density);
                lp.leftMargin += edge;
                lp.topMargin += edge;
                lp.width = Math.max(1, lp.width - 2 * edge);
                lp.height = Math.max(1, lp.height - 2 * edge);
            }
            view.setLayoutParams(lp);
            view.setEnabled(n.getBoolean("enabled"));
            String name = n.getString("name"), value = n.getString("value");
            if (view instanceof Editor) {
                Editor editor = (Editor) view;
                next = editor;
                String hint = n.optString("hint");
                if (editor != active || !hint.isEmpty())
                    editor.setHint(hint.isEmpty() ? name : hint);
                editor.setContentDescription(name);
                editor.setTextSize(TypedValue.COMPLEX_UNIT_PX, (float) n.getDouble("font"));
                editor.setTextColor(color(n.getJSONArray("color")));
                GradientDrawable background = new GradientDrawable();
                background.setColor(color(n.getJSONArray("background")));
                background.setCornerRadius(Math.max(0,
                        (float) n.optDouble("radius", 0)
                                - 3 * getResources().getDisplayMetrics().density));
                editor.setBackground(background);
                if (editor != active
                        || (ack >= sequence && !editor.pending
                                && BaseInputConnection.getComposingSpanStart(editor.getText())
                                        < 0)) {
                    if (!editor.getText().toString().equals(value))
                        editor.setText(value);
                    JSONArray sel = n.optJSONArray("selection");
                    if (sel != null && sel.getInt(0) <= value.length()
                            && sel.getInt(1) <= value.length()
                            && (editor.getSelectionStart() != sel.getInt(0)
                                    || editor.getSelectionEnd() != sel.getInt(1)))
                        editor.setSelection(sel.getInt(0), sel.getInt(1));
                }
            } else {
                if (view instanceof CompoundButton) {
                    ((CompoundButton) view).setChecked(n.optBoolean("checked"));
                    if (view instanceof CheckBox) {
                        boolean mixed = n.isNull("checked") && !value.isEmpty();
                        if (android.os.Build.VERSION.SDK_INT >= 30) {
                            view.setStateDescription(mixed ? value : null);
                            if (mixed) value = "";
                        } else {
                            view.setTag(mixed);
                        }
                    }
                } else if (!n.isNull("checked")) {
                    view.setSelected(n.getBoolean("checked"));
                }
                view.setContentDescription(value.isEmpty() ? name : name + ", " + value);
                if (view instanceof SeekBar && !n.isNull("range")) {
                    JSONArray range = n.getJSONArray("range");
                    double a = range.getDouble(0), b = range.getDouble(1);
                    view.setTag(new double[] {a, b});
                    ((SeekBar) view)
                            .setProgress((int) (1000. * (range.getDouble(2) - a) / (b - a)));
                }
            }
        }
        for (long id : new ArrayList<>(views.keySet()))
            if (!live.contains(id))
                overlay.removeView(views.remove(id));
        if (active != next) {
            removeTouchRegion();
            active = next;
            if (next == null)
                ime.hideSoftInputFromWindow(overlay.getWindowToken(), 0);
            else {
                next.bringToFront();
                next.requestFocus();
                Editor current = next;
                next.post(() -> {
                    if (active == current) {
                        positionTouchRegion();
                        ime.showSoftInput(current, 0);
                    }
                });
            }
        }
    }
}
