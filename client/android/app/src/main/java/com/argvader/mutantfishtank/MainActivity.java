package com.argvader.mutantfishtank;

import android.app.NativeActivity;
import android.os.Bundle;
import android.system.ErrnoException;
import android.system.Os;
import android.view.View;
import android.view.WindowManager;

public class MainActivity extends NativeActivity {
    /** Start options for the phone test, passed on to the app as environment variables. */
    private static final String[] OPTIONS = {"mode", "graphics"};
    private static final float DEFAULT_FPS = 60f;

    static {
        System.loadLibrary("client");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        for (String option : OPTIONS) {
            passOn(option, getIntent().getStringExtra(option));
        }
        super.onCreate(savedInstanceState);
        WindowManager.LayoutParams window = getWindow().getAttributes();
        window.preferredRefreshRate = getIntent().getFloatExtra("fps", DEFAULT_FPS);
        window.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
        getWindow().setAttributes(window);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
    }

    private static void passOn(String option, String value) {
        if (value == null) {
            return;
        }
        try {
            Os.setenv("FISHTANK_" + option.toUpperCase(java.util.Locale.ROOT), value, true);
        } catch (ErrnoException error) {
            throw new IllegalStateException("Could not pass on " + option, error);
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    private void hideSystemBars() {
        getWindow().getDecorView().setSystemUiVisibility(
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                        | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                        | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                        | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                        | View.SYSTEM_UI_FLAG_FULLSCREEN);
    }
}
