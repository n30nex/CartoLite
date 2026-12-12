package org.canadaverse.cartolite;

import java.net.URI;
import java.net.URISyntaxException;

final class NavigationPolicy {
    static final String CANADA_URL = "https://carto.canadaverse.org/";

    private NavigationPolicy() {
    }

    static boolean isTrusted(String rawUrl) {
        URI uri = secureUri(rawUrl);
        return uri != null && "carto.canadaverse.org".equalsIgnoreCase(uri.getHost())
                && effectivePort(uri) == 443;
    }

    static boolean isExternalWebLink(String rawUrl) {
        return secureUri(rawUrl) != null;
    }

    // Only canonical paths may become persisted or shared view links.
    enum Destination {
        MAP("", R.string.start_map), NETGRAPH("netgraph/", R.string.start_netgraph),
        TERMINAL("terminal/", R.string.start_terminal), FLIGHT("fly-3d/", R.string.start_flight),
        CHRONOSCOPE("chronoscope/", R.string.start_chronoscope), FIREHOSE("firehose/", R.string.start_firehose),
        PACHINKO("pachinko/", R.string.start_pachinko), LABS("labs/", R.string.start_labs);

        final String path;
        final int title;

        Destination(String path, int title) {
            this.path = path;
            this.title = title;
        }

        static Destination saved(String path) {
            for (Destination view : values()) if (view.path.equals(path)) return view;
            return null;
        }

        static Destination fromUrl(String rawUrl) {
            URI uri = isTrusted(rawUrl) ? secureUri(rawUrl) : null;
            if (uri == null) return MAP;
            // Recognize escaped letters, but never treat escaped separators as
            // part of a valid scene path.
            String raw = uri.getRawPath();
            if (raw == null || raw.contains("%2F") || raw.contains("%2f")) return MAP;
            String path = uri.getPath();
            if (path.length() <= 1) return MAP;
            Destination view = saved(path.substring(1) + (path.endsWith("/") ? "" : "/"));
            return view == null ? MAP : view;
        }
    }

    static String viewPath(String rawUrl) {
        return Destination.fromUrl(rawUrl).path;
    }

    static String lastViewUrl(String view) {
        return CANADA_URL + (Destination.saved(view) != null ? view : "");
    }

    static String startViewUrl(String preferredView, String lastView) {
        return lastViewUrl(Destination.saved(preferredView) != null ? preferredView : lastView);
    }

    private static int effectivePort(URI uri) {
        return uri.getPort() == -1 ? 443 : uri.getPort();
    }

    private static URI secureUri(String rawUrl) {
        if (rawUrl == null || rawUrl.trim().isEmpty()) {
            return null;
        }
        try {
            URI uri = new URI(rawUrl);
            return "https".equalsIgnoreCase(uri.getScheme()) && uri.getHost() != null
                    && !uri.getHost().contains("%") && uri.getRawUserInfo() == null
                    && (uri.getPort() == -1 || (uri.getPort() > 0 && uri.getPort() <= 65535))
                    ? uri : null;
        } catch (URISyntaxException ignored) {
            return null;
        }
    }
}
