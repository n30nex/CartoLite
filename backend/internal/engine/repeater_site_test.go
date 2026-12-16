package engine

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"net/http"
	"strings"
	"testing"
	"time"

	"github.com/n30nex/cartolite/backend/internal/repeater"
	"github.com/n30nex/cartolite/backend/internal/scopes"
)

func TestSiteMetadataSharesScheduledReadAndStaysPrivate(t *testing.T) {
	e := newTestEngine(t)
	now := time.Now().UnixMilli()
	key := strings.Repeat("AB", 32)
	e.upsertNode("YKF", key, "Hill", "repeater", false, 43, -80, true, now)
	e.initScopeProvider("synthetic-site-key")
	p := e.scopeProvider
	task := providerSource{URL: "https://ykf.meshmapper.net/get_repeaters.php", Kind: "repeaters", Region: "YKF", Next: now + 24*scopes.Hour}
	p.state.Sources = []providerSource{task}
	calls := 0
	p.client.Transport = scopeRoundTrip(func(r *http.Request) (*http.Response, error) {
		calls++
		body := fmt.Sprintf(`[{
			"hex_id":%q,"iata":"YKF","enabled":1,"height_m":12.5,"power_source":"solar",
			"hardware":"Field Board","is_carpeater":0,"site_notes":"private-note","admins":["private-admin"],
			"range":{"disc":{"n":50,"newest":%d,"p50_km":2,"p95_km":15,"max_km":23}},
			"scopes":[{"scope":"ykf","reported_at":%d},{"scope":"other","observed_at":%d}]
		}]`, key, now/1000, now/1000, now/1000)
		return &http.Response{StatusCode: 200, Header: http.Header{"Etag": []string{"fixture"}}, Body: io.NopCloser(strings.NewReader(body)), Request: r}, nil
	})
	result := p.fetch(context.Background(), task)
	now = time.Now().UnixMilli()
	p.apply(e, task, result, now)
	s := e.repeaterSite(key, now)
	if s == nil || s.IATA != "YKF" || s.HeightM == nil || *s.HeightM != 12.5 ||
		s.PowerSource != "solar" || s.Discovery == nil || s.Discovery.N != 50 || s.Discovery.P95KM != 15 ||
		s.FirstHop != nil || s.Carpeater == nil || *s.Carpeater || len(s.Scopes) != 1 || s.Scopes[0] != "#ykf" {
		t.Fatal("missing measured or optional site details")
	}
	data, err := json.Marshal(s)
	if err != nil || strings.Contains(string(data), key) || strings.Contains(string(data), "private-") ||
		strings.Contains(string(e.scopes.Provider), "Field Board") {
		t.Fatal("site exposed private details or entered the checkpoint")
	}
	if calls != 1 || len(e.scopes.Save().Reports) != 1 || len(e.routes) != 0 {
		t.Fatal("site changed request count, scope reports or topology")
	}
	original := s.FetchedAt
	p.apply(e, p.state.Sources[0], providerResult{status: 304}, now+24*scopes.Hour)
	if site := e.repeaterSite(key, now+24*scopes.Hour); site == nil || site.FetchedAt != original {
		t.Fatal("conditional refresh changed site observation age")
	}
	if !p.state.Sources[0].canValidateSites(now+24*scopes.Hour) || p.state.Sources[0].canValidateSites(now+48*scopes.Hour) ||
		e.repeaterSite(key, now+siteTTL) != nil {
		t.Fatal("site metadata or validator outlived its deadline")
	}
	e.initScopeProvider("synthetic-site-key")
	reloaded := e.scopeProvider.state.Sources[0]
	if e.repeaterSite(key, now) != nil || reloaded.canValidateSites(now+24*scopes.Hour) || reloaded.Next != task.Next {
		t.Fatal("restart retained a private site, validated absent data or lost the cooldown")
	}
}

func TestSiteMembershipAndRevocation(t *testing.T) {
	e := newTestEngine(t)
	now := time.Now().UnixMilli()
	e.initScopeProvider("synthetic-site-key")
	p := e.scopeProvider
	task := providerSource{URL: "https://ykf.meshmapper.net/get_repeaters.php", Kind: "repeaters", Region: "YKF"}
	member := providerSource{URL: "https://ytz.meshmapper.net/get_repeaters.php", Kind: "repeaters", Region: "YTZ"}
	p.state.Sources = []providerSource{task, member}
	keys := []string{}
	rows := []string{}
	for i, form := range []string{"valid", "missing", "disabled", "ambiguous", "wrong region", "no coordinates", "room", "duplicate", "unknown"} {
		key := strings.Repeat(fmt.Sprintf("%02X", i+1), 32)
		keys = append(keys, key)
		role, iata, enabled := "repeater", "YTZ", 1
		switch form {
		case "disabled":
			enabled = 0
		case "ambiguous":
			enabled = 2
		case "wrong region":
			iata = "YOW"
		case "room":
			role = "room_server"
		}
		if form != "unknown" {
			e.upsertNode("YTZ", key, "Radio", role, false, 43, -80, form != "no coordinates", now)
		}
		if form == "missing" {
			key = key[:16]
		}
		row := fmt.Sprintf(`{"hex_id":%q,"iata":%q,"enabled":%d,"height_m":8}`, key, iata, enabled)
		rows = append(rows, row)
		if form == "duplicate" {
			rows = append(rows, row)
		}
	}
	sites := make(map[string]*repeater.Site)
	reports, ok := decodeProviderRows([]byte("["+strings.Join(rows, ",")+"]"), now, sites)
	if !ok {
		t.Fatal("repeater export rejected")
	}
	result := providerResult{status: 200, reports: reports, sites: sites}
	p.apply(e, task, result, now)
	if len(p.sites) != 1 || e.repeaterSite(keys[0], now) == nil {
		t.Fatal("expected only one authorized, positioned, unambiguous repeater")
	}
	p.apply(e, task, providerResult{status: 200, reports: []scopes.Report{}}, now)
	if len(p.sites) != 0 {
		t.Fatal("removed metadata survived replacement")
	}
	p.apply(e, task, result, now)
	p.apply(e, member, providerResult{status: 403, failed: true}, now)
	if len(p.sites) != 0 {
		t.Fatal("revoked member data survived in group cache")
	}
}

func TestBadSiteDataDoesNotDiscardScopeEvidence(t *testing.T) {
	now := time.Now().UnixMilli()
	key := strings.Repeat("CA", 32)
	body := fmt.Sprintf(`[{"hex_id":%q,"iata":"YKF","enabled":1,"height_m":{"bad":true},"power_source":"solar",
		"range":{"disc":{"n":25,"newest":%d,"p95_km":3,"max_km":4},"first_hop":{"n":25,"newest":%d,"p50_km":1,"p95_km":3,"max_km":4}},
		"scopes":[{"scope":"ykf","reported_at":%d}]}]`, key, now/1000, now/1000+100, now/1000)
	sites := make(map[string]*repeater.Site)
	reports, ok := decodeProviderRows([]byte(body), now, sites)
	s := sites[key]
	if !ok || len(reports) != 1 || s == nil || s.HeightM != nil || s.Discovery != nil || s.FirstHop != nil || s.PowerSource != "solar" {
		t.Fatal("malformed site values retained or valid reports lost")
	}
}
