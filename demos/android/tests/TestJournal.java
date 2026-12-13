package org.zestui;

import android.app.*;
import android.content.Intent;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.accessibility.AccessibilityNodeInfo;

/** Run against the native sample on a clean emulator, with or without TalkBack. */
public final class TestJournal extends Instrumentation {
    private UiAutomation service;

    @Override
    public void onCreate(Bundle args) {
        start();
    }

    private AccessibilityNodeInfo find(AccessibilityNodeInfo node, String name) {
        if (node == null)
            return null;
        if (name.equals(String.valueOf(node.getContentDescription()))
                || name.equals(String.valueOf(node.getText())))
            return node;
        for (int i = 0; i < node.getChildCount(); i++) {
            AccessibilityNodeInfo match = find(node.getChild(i), name);
            if (match != null)
                return match;
        }
        return null;
    }

    private AccessibilityNodeInfo await(String name, boolean visible) {
        long deadline = SystemClock.uptimeMillis() + 10000;
        do {
            AccessibilityNodeInfo root = service.getRootInActiveWindow();
            AccessibilityNodeInfo node = find(root, name);
            if (root != null && (node != null) == visible)
                return node;
            SystemClock.sleep(100);
        } while (SystemClock.uptimeMillis() < deadline);
        throw new AssertionError("Expected " + name + " visible=" + visible);
    }

    private void action(AccessibilityNodeInfo node, int command, Bundle args) {
        if (!node.performAction(command, args))
            throw new AssertionError("Rejected accessibility action " + command);
    }

    @Override
    public void onStart() {
        Bundle result = new Bundle();
        try {
            service = getUiAutomation(UiAutomation.FLAG_DONT_SUPPRESS_ACCESSIBILITY_SERVICES);
            Intent intent = new Intent(Intent.ACTION_MAIN)
                                    .setClassName("org.zestui.journal", "org.zestui.ZestActivity")
                                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            startActivitySync(intent);
            AccessibilityNodeInfo row = await("Свет над Ладогой", true);
            if (!row.isScrollable())
                throw new AssertionError("No scroll action");
            action(row, AccessibilityNodeInfo.ACTION_SCROLL_FORWARD, null);
            await("Свет над Ладогой", false);
            action(await("Избранное", true), AccessibilityNodeInfo.ACTION_CLICK, null);
            await("Сосны на ветру", true);
            await("Тропа в ельнике", false);
            action(await("Поиск", true), AccessibilityNodeInfo.ACTION_CLICK, null);
            long deadline = SystemClock.uptimeMillis() + 8000;
            AccessibilityNodeInfo field;
            do {
                SystemClock.sleep(100);
                field = await("Поиск", true);
            } while (!field.isFocused() && SystemClock.uptimeMillis() < deadline);
            if (!field.isFocused() || !field.isEditable())
                throw new AssertionError("No native editor");
            Bundle text = new Bundle();
            String query = "Я😃й";
            text.putCharSequence(
                    AccessibilityNodeInfo.ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE, query);
            action(field, AccessibilityNodeInfo.ACTION_SET_TEXT, text);
            await("Записей не найдено", true);
            Bundle range = new Bundle();
            range.putInt(AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_START_INT, 1);
            range.putInt(AccessibilityNodeInfo.ACTION_ARGUMENT_SELECTION_END_INT, 3);
            action(await(query, true), AccessibilityNodeInfo.ACTION_SET_SELECTION, range);
            SystemClock.sleep(450);
            field = await(query, true);
            if (field.getTextSelectionStart() != 1 || field.getTextSelectionEnd() != 3)
                throw new AssertionError("Selection did not survive a Zest frame");
            result.putString("stream", "PASS: scroll, activate, edit, filter, UTF-16 selection\n");
            finish(Activity.RESULT_OK, result);
        } catch (Throwable error) {
            result.putString("stream", android.util.Log.getStackTraceString(error));
            finish(Activity.RESULT_CANCELED, result);
        }
    }
}
