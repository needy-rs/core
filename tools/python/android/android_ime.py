import hashlib
import json
from pathlib import Path
import sys


root = Path(sys.argv[1]) / "miniquad"
activity = root / "java/MainActivity.java"
source = activity.read_text()
start = source.index("    public WindowInsets onApplyWindowInsets(")
end = source.index("\n    }", start)
source = (
    source[:start]
    + """    public WindowInsets onApplyWindowInsets(View v, WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 30) {
            ((MainActivity)getContext()).updateImeHeight(
                insets.getInsets(WindowInsets.Type.ime()).bottom);
        }
        return insets;"""
    + source[end:]
)
replacements = [
    (
        "ResizingLayout layout = new ResizingLayout(this);",
        "final ResizingLayout layout = new ResizingLayout(this);",
    ),
    (
        "setContentView(layout);",
        """getWindow().setSoftInputMode(LayoutParams.SOFT_INPUT_ADJUST_NOTHING);
        setContentView(layout);
        if (Build.VERSION.SDK_INT < 30) {
            layout.getViewTreeObserver().addOnGlobalLayoutListener(
                new android.view.ViewTreeObserver.OnGlobalLayoutListener() {
                public void onGlobalLayout() {
                    android.graphics.Rect visible = new android.graphics.Rect();
                    layout.getWindowVisibleDisplayFrame(visible);
                    int hidden = layout.getRootView().getHeight() - visible.bottom;
                    updateImeHeight(hidden > layout.getHeight() / 5 ? hidden : 0);
                }
            });
        }""",
    ),
    (
        "private QuadSurface view;",
        "private QuadSurface view;\n    private static native void gamePaused(boolean paused);\n"
        + (Path(__file__).with_name("android_movie.java.inc")).read_text(encoding="utf-8"),
    ),
    ("QuadNative.activityOnPause();", "gamePaused(true);\n        QuadNative.activityOnPause();"),
    (
        "QuadNative.activityOnResume();",
        "QuadNative.activityOnResume();\n        gamePaused(false);",
    ),
    (
        "character = characters.charAt(0);",
        """for (int i = 0; i < characters.length();) {
                        int codePoint = characters.codePointAt(i);
                        QuadNative.surfaceOnCharacter(codePoint);
                        i += Character.charCount(codePoint);
                    }
                    return true;""",
    ),
    (
        "InputConnection connection = super.onCreateInputConnection(outAttrs);",
        """outAttrs.inputType = android.text.InputType.TYPE_CLASS_TEXT
                | android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
        outAttrs.imeOptions = EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI;
        InputConnection connection = new android.view.inputmethod.BaseInputConnection(this, true) {
            private void emitText(CharSequence text) {
                for (int i = 0; i < text.length();) {
                    int codePoint = Character.codePointAt(text, i);
                    QuadNative.surfaceOnCharacter(codePoint);
                    i += Character.charCount(codePoint);
                }
            }

            @Override
            public boolean commitText(CharSequence text, int newCursorPosition) {
                boolean accepted = super.commitText(text, newCursorPosition);
                if (accepted) emitText(text);
                getEditable().clear();
                return accepted;
            }

            @Override
            public boolean finishComposingText() {
                android.text.Editable editable = getEditable();
                String text = editable == null ? "" : editable.toString();
                boolean accepted = super.finishComposingText();
                if (accepted && !text.isEmpty()) emitText(text);
                if (editable != null) editable.clear();
                return accepted;
            }

            @Override
            public boolean deleteSurroundingText(int before, int after) {
                android.text.Editable editable = getEditable();
                if (editable != null && editable.length() > 0)
                    return super.deleteSurroundingText(before, after);
                for (int i = 0; i < before; i++) QuadNative.surfaceOnCharacter(8);
                return true;
            }

            @Override
            public boolean deleteSurroundingTextInCodePoints(int before, int after) {
                android.text.Editable editable = getEditable();
                if (editable != null && editable.length() > 0)
                    return super.deleteSurroundingTextInCodePoints(before, after);
                return deleteSurroundingText(before, after);
            }

            @Override
            public boolean performEditorAction(int action) {
                finishComposingText();
                QuadNative.surfaceOnKeyDown(KeyEvent.KEYCODE_ENTER);
                QuadNative.surfaceOnKeyUp(KeyEvent.KEYCODE_ENTER);
                return true;
            }
        };""",
    ),
    (
        "            public boolean performEditorAction(int action) {",
        """            public boolean sendKeyEvent(KeyEvent event) {
                if (event.getKeyCode() == KeyEvent.KEYCODE_DEL) {
                    if (event.getAction() == KeyEvent.ACTION_DOWN) {
                        QuadNative.surfaceOnCharacter(8);
                        return true;
                    }
                    if (event.getAction() == KeyEvent.ACTION_UP) return true;
                }
                return super.sendKeyEvent(event);
            }

            @Override
            public boolean performEditorAction(int action) {""",
    ),
    (
        "public void showKeyboard(final boolean show) {",
        """private boolean pendingKeyboard;
    private int fieldBottom;
    private int imeHeight;

    void updateImeHeight(int height) {
        imeHeight = height;
        int overlap = fieldBottom - (view.getHeight() - height);
        view.setTranslationY(-Math.min(height, Math.max(0, overlap)));
    }

    public void setFieldBottom(final int bottom) {
        runOnUiThread(new Runnable() {
            public void run() {
                fieldBottom = bottom;
                updateImeHeight(imeHeight);
            }
        });
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused && pendingKeyboard) showKeyboard(true);
    }

    public void showKeyboard(final boolean show) {""",
    ),
    (
        "imm.showSoftInput(view, 0);",
        """view.requestFocus();
                        pendingKeyboard = !view.hasWindowFocus();
                        if (!pendingKeyboard) imm.showSoftInput(view, 0);""",
    ),
    (
        "imm.hideSoftInputFromWindow(view.getWindowToken(),0);",
        """pendingKeyboard = false;
                        imm.hideSoftInputFromWindow(view.getWindowToken(),0);""",
    ),
]
for old, new in replacements:
    if (
        old.startswith("InputConnection connection")
        and "public boolean sendKeyEvent(KeyEvent event)" in source
    ):
        continue
    if new in source:
        continue
    if source.count(old) != 1:
        raise RuntimeError(f"Unexpected miniquad Android template in {activity}: {old}")
    source = source.replace(old, new)

manifest = root / ".cargo-checksum.json"
checksums = json.loads(manifest.read_text())
activity.write_text(source)
checksums["files"]["java/MainActivity.java"] = hashlib.sha256(activity.read_bytes()).hexdigest()
manifest.write_text(json.dumps(checksums))
