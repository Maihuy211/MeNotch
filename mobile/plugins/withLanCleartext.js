const { withAndroidManifest } = require("expo/config-plugins");

/**
 * Enables cleartext local LAN WebSocket traffic (`ws://192.168.x.x:<port>/ws`) on Android 9+
 * while keeping 4G E2EE Relay strictly over HTTPS/WSS (`https://...workers.dev`).
 */
module.exports = function withLanCleartext(config) {
  return withAndroidManifest(config, (cfg) => {
    const app = cfg.modResults.manifest.application?.[0];
    if (app && app.$) {
      app.$["android:usesCleartextTraffic"] = "true";
    }
    return cfg;
  });
};
