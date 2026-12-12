package org.canadaverse.cartolite;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertEquals;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public final class NavigationPolicyTest {
    @Test public void everyViewRoundTripsWithoutSharingSelectionOrQuery() {
        for (NavigationPolicy.Destination view : NavigationPolicy.Destination.values()) {
            String url = NavigationPolicy.CANADA_URL + view.path;
            assertEquals(view.path, NavigationPolicy.viewPath(url + "?node=synthetic#detail"));
            assertEquals(url, NavigationPolicy.startViewUrl("last", view.path));
            assertEquals(url, NavigationPolicy.startViewUrl(view.path, "pachinko/"));
        }
        assertEquals("fly-3d/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "fly-3d"));
        assertEquals("", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "fly-3d%2F"));
        assertEquals("netgraph/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "%6Eetgraph/?node=synthetic"));
        assertEquals("", NavigationPolicy.viewPath("https://other.example/fly-3d/"));
    }

    @Test public void pachinkoSharesRestoresAndStartsOnlyOnCanada() {
        assertEquals("pachinko/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "pachinko/?node=synthetic"));
        assertEquals("pachinko/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "pachinko"));
        assertEquals(NavigationPolicy.CANADA_URL + "pachinko/", NavigationPolicy.startViewUrl("last", "pachinko/"));
        assertEquals(NavigationPolicy.CANADA_URL + "pachinko/", NavigationPolicy.startViewUrl("pachinko/", "netgraph/"));
        assertEquals("", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "pachinko-other/"));
        assertEquals("", NavigationPolicy.viewPath("https://example.invalid/pachinko/"));
    }
    @Test public void firehoseSharesRestoresAndStartsOnlyOnCanada() {
        assertEquals("firehose/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "firehose/?node=synthetic"));
        assertEquals("firehose/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "firehose"));
        assertEquals(NavigationPolicy.CANADA_URL + "firehose/", NavigationPolicy.startViewUrl("last", "firehose/"));
        assertEquals(NavigationPolicy.CANADA_URL + "firehose/", NavigationPolicy.startViewUrl("firehose/", "netgraph/"));
        assertEquals("", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "firehose-other/"));
        assertEquals("", NavigationPolicy.viewPath("https://example.invalid/firehose/"));
    }
    @Test public void chronoscopeSharesRestoresAndStartsOnlyOnCanada() {
        assertEquals("chronoscope/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "chronoscope/?node=synthetic"));
        assertEquals("chronoscope/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "chronoscope"));
        assertEquals(NavigationPolicy.CANADA_URL + "chronoscope/", NavigationPolicy.startViewUrl("last", "chronoscope/"));
        assertEquals(NavigationPolicy.CANADA_URL + "chronoscope/", NavigationPolicy.startViewUrl("chronoscope/", "netgraph/"));
        assertEquals("", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "chronoscope-other/"));
        assertEquals("", NavigationPolicy.viewPath("https://example.invalid/chronoscope/"));
    }
    @Test public void terminalSharesRestoresAndStartsOnlyOnCanada() {
        assertEquals("terminal/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "terminal/?node=example"));
        assertEquals("terminal/", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "terminal"));
        assertEquals(NavigationPolicy.CANADA_URL + "terminal/", NavigationPolicy.startViewUrl("last", "terminal/"));
        assertEquals(NavigationPolicy.CANADA_URL + "terminal/", NavigationPolicy.startViewUrl("terminal/", "netgraph/"));
        assertEquals("", NavigationPolicy.viewPath(NavigationPolicy.CANADA_URL + "terminal-other/"));
        assertEquals("", NavigationPolicy.viewPath("https://example.invalid/terminal/"));
    }
    @Test public void startViewChoiceIsLocalAndCannotSelectAnotherServer() {
        assertEquals(NavigationPolicy.CANADA_URL + "netgraph/", NavigationPolicy.startViewUrl("last", "netgraph/"));
        assertEquals(NavigationPolicy.CANADA_URL, NavigationPolicy.startViewUrl("", "netgraph/"));
        assertEquals(NavigationPolicy.CANADA_URL + "labs/", NavigationPolicy.startViewUrl("labs/", "netgraph/"));
        assertEquals(NavigationPolicy.CANADA_URL + "labs/", NavigationPolicy.startViewUrl(null, "labs/"));
        assertEquals(NavigationPolicy.CANADA_URL + "labs/", NavigationPolicy.startViewUrl("https://example.invalid/", "labs/"));
        assertEquals(NavigationPolicy.CANADA_URL, NavigationPolicy.startViewUrl("corrupt", "https://example.invalid/"));
    }
    @Test public void restoresOnlyCanadaViews() {
        assertEquals("https://carto.canadaverse.org/labs/", NavigationPolicy.lastViewUrl("labs/"));
        assertEquals("https://carto.canadaverse.org/", NavigationPolicy.lastViewUrl("https://example.invalid"));
        assertEquals("labs/", NavigationPolicy.viewPath("https://carto.canadaverse.org/labs/?experiment=mesh-loom"));
    }

    @Test
    public void trustedOriginRequiresExactHttpsHost() {
        assertTrue(NavigationPolicy.isTrusted("https://carto.canadaverse.org/"));
        assertTrue(NavigationPolicy.isTrusted("https://carto.canadaverse.org/labs/?experiment=packet-pond"));
        assertTrue(NavigationPolicy.isTrusted("https://CARTO.canadaverse.org/?embed=background"));
        assertTrue(NavigationPolicy.isTrusted("https://carto.canadaverse.org:443/api/state"));
        assertFalse(NavigationPolicy.isTrusted("http://carto.canadaverse.org/"));
        assertFalse(NavigationPolicy.isTrusted("https://carto.canadaverse.org.evil.example/"));
        assertFalse(NavigationPolicy.isTrusted("https://user@carto.canadaverse.org/"));
        assertFalse(NavigationPolicy.isTrusted("https://carto.canadaverse.org:444/"));
    }

    @Test
    public void onlyHttpsLinksCanLeaveTheApp() {
        assertTrue(NavigationPolicy.isExternalWebLink("https://canadaverse.org/"));
        assertFalse(NavigationPolicy.isExternalWebLink("http://example.org/"));
        assertFalse(NavigationPolicy.isExternalWebLink("intent://carto.canadaverse.org/"));
        assertFalse(NavigationPolicy.isExternalWebLink("file:///data/local/tmp/test"));
        assertFalse(NavigationPolicy.isExternalWebLink("javascript:alert(1)"));
        assertFalse(NavigationPolicy.isExternalWebLink("https://user:password@example.org/"));
        assertFalse(NavigationPolicy.isExternalWebLink("https://example.org:65536/"));
    }

    @Test
    public void lastViewDoesNotPersistQueriesOrUnrelatedPaths() {
        assertEquals("netgraph/", NavigationPolicy.viewPath("https://carto.canadaverse.org/netgraph/?node=example#focus"));
        assertEquals("", NavigationPolicy.viewPath("https://carto.canadaverse.org/?node=example"));
        assertEquals("", NavigationPolicy.viewPath("https://carto.canadaverse.org/netgraph-other/"));
        assertEquals("", NavigationPolicy.viewPath("https://other.example/netgraph/"));
        assertEquals("", NavigationPolicy.viewPath(null));
    }
}
