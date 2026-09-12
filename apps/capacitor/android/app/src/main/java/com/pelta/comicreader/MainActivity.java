package com.pelta.comicreader;

import android.os.Bundle;

import com.getcapacitor.BridgeActivity;

public class MainActivity extends BridgeActivity {
    @Override
    public void onCreate(Bundle savedInstanceState) {
        registerPlugin(OpenComicPlugin.class);
        super.onCreate(savedInstanceState);
    }
}
