import type { Map as MapLibreMap, ExpressionSpecification } from 'maplibre-gl';
import type { NodeV2 } from './types';
import { scopeColor } from './scopes';
import boundaryURL from './assets/iata-boundaries.geojson?url';

// A code can own both a published zone and a planning extension. Preserve
// every polygon and its source. This layer never assigns a station to a scope.
const source = 'scope-iata';
const layers = ['iata-field','iata-planning','iata-zone','iata-caption'];
const before = 'scope-fringe';
const credit = 'IATA © <a href="https://meshcore.ca/assets/regions/NOTICE.txt">MeshCore Canada</a> · <a href="https://meshmapper.net/">MeshMapper zone owners</a> · OpenStreetMap contributors (ODbL) · <a href="https://www.geoboundaries.org/">geoBoundaries</a> (CC BY 4.0)';
const installed = new WeakSet<MapLibreMap>();

export function updateRegions(map: MapLibreMap, enabled: boolean, _nodes: Iterable<NodeV2>, light: boolean): void {
  if (!enabled && !map.getSource(source)) return;
  if (!map.getSource(source)) {
    map.addSource(source, { type:'geojson', data:boundaryURL, maxzoom:12, tolerance:0, attribution:credit });
    if (!installed.has(map)) {
      installed.add(map);
      map.on('error', event => {
        if ('sourceId' in event && event.sourceId === source) map.getContainer().dataset.scopeRegions = 'error';
      });
    }
  }
  const planning: ExpressionSpecification = ['==',['get','regionSource'],'meshcore-canada'];
  const tint = regionalTint(light);
  if (!map.getLayer('iata-field')) {
    map.addLayer({ id:'iata-field', source, type:'fill', paint:{
      'fill-color':tint, 'fill-opacity':['case',planning,.047,.14],
    }}, before);
    map.addLayer({ id:'iata-planning', source, type:'line', filter:planning, paint:{
      'line-color':tint, 'line-width':1.3, 'line-dasharray':[3,3], 'line-opacity':.64,
    }}, before);
    map.addLayer({ id:'iata-zone', source, type:'line', filter:['!',planning], paint:{
      'line-color':tint, 'line-width':['interpolate',['linear'],['zoom'],3,1.25,10,2.2], 'line-opacity':.86,
    }}, before);
    map.addLayer({ id:'iata-caption', source, type:'symbol', minzoom:4.5, layout:{
      'text-field':['concat',['get','code'],['case',planning,' ···','']],
      'text-size':12, 'text-padding':18, 'text-font':['Open Sans Regular'],
    }, paint:{'text-color':tint,'text-halo-width':1.5,'text-halo-color':light?'#fff':'#081321'} }, before);
  }
  for (const id of layers) map.setLayoutProperty(id,'visibility',enabled ? 'visible':'none');
  if (enabled) {
    map.setPaintProperty('iata-field','fill-color',tint);
    map.setPaintProperty('iata-zone','line-color',tint);
    map.setPaintProperty('iata-planning','line-color',tint);
    map.setPaintProperty('iata-caption','text-color',tint);
    map.setPaintProperty('iata-caption','text-halo-color',light?'#fff':'#081321');
  }
  map.getContainer().dataset.scopeRegions = enabled ? 'iata' : 'off';
}

// Derive the legend hue from the exact, lower-case regional scope label.
// No station or report is assigned by this visual lookup.
const codes = 'xcm xph yam ybl ybr ycd yeg yfb yfc ygk yhz yka ykf ylk ylw yml ymm yow ypa yqa yqb yqf yqi yqk yql yqm yqq yqr yqt yqu yqy ysb yse ysj ytf yth ytr yts yul yvo yvp yvr ywg yws yxc yxe yxs yxt yxu yxx yxy yyb yyc yyg yyj yyq yyr yyt yyy yyz yzf yzv'.split(' ');
function regionalTint(light: boolean): ExpressionSpecification {
  const [first, ...others] = codes;
  if (!first) throw new Error('Missing IATA catalogue');
  return ['match',['get','tag'],first,scopeColor('#'+first,light),
    ...others.flatMap(tag => [tag, scopeColor('#'+tag,light)]),light?'#586273':'#b6c5d4'] as ExpressionSpecification;
}
