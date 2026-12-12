package org.canadaverse.cartolite;

import android.app.Activity;
import android.app.Dialog;
import android.content.SharedPreferences;
import android.content.res.ColorStateList;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.ColorDrawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.view.Window;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.Switch;
import android.widget.TextView;

/** One window for native device settings. The live scene keeps its own camera and focus. */
final class SettingsSheet extends Dialog {
    private static final int PANEL = 0xff08141a;
    private static final int PRIMARY = 0xffeeffff;
    private static final int ACCENT = 0xff78e4d4;
    private final LinearLayout panel;
    private final SharedPreferences preferences;

    SettingsSheet(Activity activity, SharedPreferences preferences, String url) {
        super(activity);
        this.preferences = preferences;
        requestWindowFeature(Window.FEATURE_NO_TITLE);
        setTitle(R.string.settings_title);
        setCanceledOnTouchOutside(true);
        ScrollView scroll = new ScrollView(activity);
        scroll.setId(R.id.settings_sheet);
        scroll.setOverScrollMode(View.OVER_SCROLL_IF_CONTENT_SCROLLS);
        panel = new LinearLayout(activity);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(dp(16), dp(14), dp(16), dp(20));
        scroll.setBackground(surface(PANEL, 24));
        scroll.setClipToOutline(true);
        scroll.addView(panel, new ScrollView.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT));

        LinearLayout header = new LinearLayout(activity);
        header.setGravity(Gravity.CENTER_VERTICAL);
        TextView heading = new TextView(activity);
        heading.setText(R.string.settings_title);
        heading.setTextColor(PRIMARY);
        heading.setTextSize(21);
        heading.setTypeface(Typeface.DEFAULT_BOLD);
        heading.setPaddingRelative(dp(6), 0, dp(6), 0);
        header.addView(heading, new LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f));
        Button done = new Button(activity);
        done.setId(R.id.close_settings);
        done.setText(R.string.close_settings);
        done.setTextColor(ACCENT);
        done.setAllCaps(false);
        done.setMinHeight(dp(48));
        done.setBackground(actionBackground(PANEL, 16));
        done.setOnClickListener(view -> dismiss());
        header.addView(done);
        panel.addView(header);

        TextView scene = new TextView(activity);
        scene.setText(activity.getString(R.string.current_scene,
                activity.getString(NavigationPolicy.Destination.fromUrl(url).title)));
        scene.setTextColor(0xffaec6ce);
        scene.setTextSize(14);
        scene.setPaddingRelative(dp(6), 0, dp(6), dp(12));
        panel.addView(scene);
        setContentView(scroll);
        Window window = getWindow();
        if (window != null) {
            window.setBackgroundDrawable(new ColorDrawable(Color.TRANSPARENT));
            window.setGravity(Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL);
            window.setDimAmount(0.48f);
            window.setWindowAnimations(R.style.SettingsMotion);
        }
    }

    void fit(int available) {
        Window window = getWindow();
        if (window == null) return;
        int width = Math.max(dp(160), Math.min(dp(470), available - dp(20)));
        WindowManager.LayoutParams params = window.getAttributes();
        if (params.width == width && params.y == dp(10)) return;
        params.width = width;
        params.height = WindowManager.LayoutParams.WRAP_CONTENT;
        params.y = dp(10);
        window.setAttributes(params);
    }

    Button action(int label, Runnable action) {
        Button button = new Button(getContext());
        button.setAllCaps(false);
        button.setText(label);
        button.setTextColor(PRIMARY);
        button.setGravity(Gravity.START | Gravity.CENTER_VERTICAL);
        button.setTextSize(15);
        button.setMinHeight(dp(50));
        button.setCompoundDrawablePadding(dp(12));
        button.setPaddingRelative(dp(16), dp(10), dp(16), dp(10));
        button.setOnClickListener(view -> {
            dismiss();
            action.run();
        });
        row(button, label == R.string.share_view ? 16 : 5);
        return button;
    }

    void toggle(int id, int label, String key, Runnable apply) {
        Switch toggle = new Switch(getContext());
        toggle.setId(id);
        toggle.setText(label);
        toggle.setTextSize(15);
        toggle.setTextColor(PRIMARY);
        toggle.setSwitchPadding(dp(12));
        toggle.setMinHeight(dp(54));
        toggle.setGravity(Gravity.CENTER_VERTICAL);
        toggle.setPaddingRelative(dp(16), dp(8), dp(16), dp(8));
        toggle.setChecked(preferences.getBoolean(key, true));
        toggle.setOnCheckedChangeListener((button, checked) -> {
            preferences.edit().putBoolean(key, checked).apply();
            apply.run();
        });
        row(toggle, 5);
    }

    private void row(View view, int spacing) {
        view.setBackground(actionBackground(0xff0f242c, 13));
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(spacing);
        panel.addView(view, params);
    }

    private GradientDrawable surface(int color, int radius) {
        GradientDrawable shape = new GradientDrawable();
        shape.setCornerRadius(dp(radius));
        shape.setColor(color);
        shape.setStroke(dp(1), 0x405be8d0);
        return shape;
    }

    private RippleDrawable actionBackground(int color, int radius) {
        return new RippleDrawable(ColorStateList.valueOf(0x335be8d0), surface(color, radius), null);
    }

    private int dp(int value) {
        return Math.round(value * getContext().getResources().getDisplayMetrics().density);
    }
}
