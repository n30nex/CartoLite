# CartoLite for Android

Canada-only Android 1.2.1 (version code 9), package `org.canadaverse.cartolite`.
Android 8/API 26 minimum and API 36 target. The native settings sheet shows the current
scene and startup preference, screen wake, fullscreen, share, external browser and reload.
Long-press the launcher icon for direct links to Netgraph or Terminal.
The animated loading and retry screens, settings, shortcuts and lifecycle are native.
The live web renderer still owns navigation between scenes, map controls and packet graphics.
A single list of three Canada destinations controls launch choices and canonical sharing.
Saved start views, last views and old links for retired pages open Map.
An incoming link can keep a public node selection during that transition.
No query or selected node is stored in the last-view preference or shared URL.
The update keeps the package, existing signing certificate, cookies policy and saved preferences.

The live frontend defaults the Android app to **Full motion** and **Spectacle**.
Saved Full, System or Reduced choices take precedence; change them in Display.
Ordinary browsers retain their system-motion default. This behavior uses the
existing app user-agent marker, so the published 1.0.0 APK also receives the
update without reinstalling. Sound stays opt-in and graphics quality stays
automatic.

## Build and acceptance

Build and test only in GitHub Actions. The main CI workflow runs strict lint,
unit tests, release assembly and synthetic WebView instrumentation on API 26
and 36. Fixture pages are debug-only and never contact the live site.

After successful main CI, run **Sign tested Android candidate** with that CI
run ID. It downloads the exact unsigned APK, signs without rebuilding, verifies
the existing public certificate, and retains the APK, checksum and manifest.
Signing secrets are repository secrets; never put keys or passwords in Git,
arguments, logs, artifacts or the hosting directory.

Physical-device testing is optional and its status must be disclosed in release
notes. Before publication, require the API 26/36 synthetic checks and verify the
exact signed candidate's package, certificate and hash. When testing a device,
preserve installed app data, install that exact candidate, and check
portrait/landscape, Back, deep links, sleep/resume, offline/retry and gesture-
unlocked sound. Publish the accepted artifact and checksum at the versioned
Canadaverse download path. Keep the previous signed APK for recovery.

The app accepts only the Canada HTTPS origin internally. It does not include
MQTT credentials, map keys, account or analytics SDKs, a JavaScript bridge,
background services, custom servers or downloaded audio.
