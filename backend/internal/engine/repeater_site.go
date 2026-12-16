package engine

import (
	"encoding/json"
	"time"

	"github.com/n30nex/cartolite/backend/internal/repeater"
	"github.com/n30nex/cartolite/backend/internal/scopes"
)

// Decode only documented site fields from the already scheduled repeater
// export. Optional values are independent so a malformed measurement cannot
// invalidate a scope report or a whole group of repeaters.
type providerSiteFields struct {
	Enabled     json.RawMessage `json:"enabled"`
	HeightM     json.RawMessage `json:"height_m"`
	HeightASLM  json.RawMessage `json:"height_asl_m"`
	PowerSource json.RawMessage `json:"power_source"`
	Carpeater   json.RawMessage `json:"is_carpeater"`
	Hardware    json.RawMessage `json:"hardware"`
	Antenna     json.RawMessage `json:"antenna"`
	Power       json.RawMessage `json:"power"`
	Range       json.RawMessage `json:"range"`
}

func siteValue[T any](raw json.RawMessage) T {
	var value T
	if len(raw) == 0 || len(raw) > 512 || json.Unmarshal(raw, &value) != nil {
		var zero T
		return zero
	}
	return value
}

func siteRange(raw json.RawMessage, now int64) *repeater.Range {
	var r struct {
		N      int64    `json:"n"`
		Newest int64    `json:"newest"`
		P50    *float64 `json:"p50_km"`
		P95    *float64 `json:"p95_km"`
		Max    *float64 `json:"max_km"`
	}
	if len(raw) == 0 || json.Unmarshal(raw, &r) != nil || r.N < 20 ||
		r.Newest <= 0 || r.Newest > now/1000 || r.P50 == nil || r.P95 == nil || r.Max == nil {
		return nil
	}
	return &repeater.Range{N: r.N, Newest: r.Newest * 1000, P50KM: *r.P50, P95KM: *r.P95, MaxKM: *r.Max}
}

func (row *providerRepeater) site(now int64, entries []providerScopeEntry) *repeater.Site {
	if siteValue[int](row.Enabled) != 1 {
		return nil
	}
	s := repeater.Site{
		IATA:        row.Region,
		FetchedAt:   now,
		HeightM:     siteValue[*float64](row.HeightM),
		HeightASLM:  siteValue[*float64](row.HeightASLM),
		PowerSource: siteValue[string](row.PowerSource),
		Hardware:    siteValue[string](row.Hardware),
		Antenna:     siteValue[string](row.Antenna),
		Power:       siteValue[string](row.Power),
	}
	if flag := siteValue[*int](row.Carpeater); flag != nil && (*flag == 0 || *flag == 1) {
		mobile := *flag == 1
		s.Carpeater = &mobile
	}
	// Only direct reports and uploaded settings belong here. Do not promote
	// provider packet counters to evidence of a repeater's configuration.
	for _, entry := range entries {
		for _, at := range []*int64{entry.Reported, entry.Uploaded} {
			if at != nil && *at >= (now-30*24*scopes.Hour)/1000 && *at <= now/1000 {
				s.Scopes = append(s.Scopes, entry.Name)
				break
			}
		}
	}
	var ranges struct {
		Discovery json.RawMessage `json:"disc"`
		FirstHop  json.RawMessage `json:"first_hop"`
	}
	if len(row.Range) > 0 && len(row.Range) <= 8192 && json.Unmarshal(row.Range, &ranges) == nil {
		s.Discovery = siteRange(ranges.Discovery, now)
		s.FirstHop = siteRange(ranges.FirstHop, now)
	}
	return repeater.CleanSite(s, time.UnixMilli(now))
}

type cachedProviderSite struct {
	sourceRegion string
	site         *repeater.Site
}

const siteTTL = 72 * scopes.Hour

func (source providerSource) canValidateSites(now int64) bool {
	return source.sitesFetchedAt > 0 && source.sitesFetchedAt <= now &&
		now-source.sitesFetchedAt < siteTTL-24*scopes.Hour
}

// On the ingest owner, replace this export, including rows that disappeared
// or were disabled. A group export may contain several authorized IATAs.
func (p *scopeProvider) replaceSites(e *Engine, source providerSource, sites map[string]*repeater.Site, allowed map[string]bool, now int64) {
	for key, cached := range p.sites {
		_, replaced := sites[key]
		if replaced || cached.sourceRegion == source.Region || now-cached.site.FetchedAt >= siteTTL {
			delete(p.sites, key)
		}
	}
	if p.sites == nil {
		p.sites = make(map[string]cachedProviderSite)
	}
	for key, site := range sites {
		if site == nil || !allowed[site.IATA] || len(p.sites) >= maxNodes {
			continue
		}
		node := e.nodeIDs[opaqueID("n", key)]
		if node == nil || node.Key != key || node.Role != "repeater" || !node.HasCoords {
			continue
		}
		p.sites[key] = cachedProviderSite{sourceRegion: source.Region, site: site}
	}
}

// Only the engine owner looks up sites for currently located repeater keys.
// Revalidation never rewrites the original fetch or measurement timestamp.
func (e *Engine) repeaterSite(key string, now int64) *repeater.Site {
	if e.scopeProvider == nil {
		return nil
	}
	site := e.scopeProvider.sites[key].site
	if site == nil || site.FetchedAt > now || now-site.FetchedAt >= siteTTL {
		return nil
	}
	return site
}
