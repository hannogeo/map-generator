<template>
  <div class="app-shell">
    <div class="workspace-top">
      <div class="workspace-top-inner">
        <div class="tabbar">
          <div
            v-for="tab in tabs"
            :key="tab.id"
            class="tab"
            :class="{ active: tab.id === activeTabId, running: tab.running }"
            @click="switchTab(tab.id)"
            :title="tab.name"
          >
            <img class="tab-icon" src="./assets/app-icon.png" alt="" />
            <span class="tab-name">{{ displayTabName(tab) }}</span>
            <span v-if="tab.running" class="tab-dot" title="Generating"></span>
            <button class="tab-close" @click.stop="closeTab(tab.id)" :title="tabs.length === 1 ? 'Reset tab' : 'Close tab'">×</button>
          </div>
          <button v-if="tabs.length < MAX_TABS" class="tab-add" @click="addTab" title="New tab" aria-label="New tab">
            <svg viewBox="0 0 12 12" width="12" height="12" aria-hidden="true"><path d="M6 1v10M1 6h10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>
          </button>
        </div>
        <div class="bookmarkbar">
          <span class="bookmarkbar-label">Bookmarks</span>
          <div class="bookmarkbar-items">
            <button
              v-for="bookmark in bookmarks"
              :key="bookmark.id"
              class="bookmark"
              @click="applyBookmark(bookmark)"
              @mousedown.middle.prevent
              @auxclick="onBookmarkAuxClick($event, bookmark)"
              @contextmenu="onBookmarkContextMenu($event, bookmark)"
              :title="bookmark.name + ' (middle-click opens a new tab, right-click to delete)'"
            >
              <img class="bookmark-icon" src="./assets/app-icon.png" alt="" />
              <span class="bookmark-name">{{ bookmark.name }}</span>
            </button>
            <span v-if="!bookmarks.length" class="bookmark-empty">Save current settings as a bookmark</span>
          </div>
          <button class="bookmark-save" @click="openBookmarkPrompt" title="Save current settings as bookmark">
            <svg viewBox="0 0 12 12" width="11" height="11" aria-hidden="true"><path d="M6 1v10M1 6h10" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round"/></svg>
            <span>Save</span>
          </button>
        </div>
      </div>
    </div>

    <div class="workspace-main">
      <div id="map"></div>

      <div v-if="updateAvailable" class="update-banner update-banner-below">
        <span>Update {{ updateVersion }} available</span>
        <div class="update-progress" v-if="updating">
          <div class="update-progress-bar" :style="{ width: updateProgress + '%' }"></div>
        </div>
        <button @click="installUpdate" :disabled="updating">{{ updating ? 'Downloading… ' + updateProgress + '%' : 'Download & restart' }}</button>
        <span v-if="updateError" class="update-error">{{ updateError }}</span>
      </div>

      <div class="columns">
      <div class="column left">
        <div class="logo">
          <span>Map Generator</span>
          <span class="version">v{{ appVersion }}</span>
        </div>

        <details class="section" :open="openSections.general" @toggle="onSectionToggle('general', $event)">
          <summary>General</summary>
          <div class="body">
            <div class="field">
              <span>Map theme</span>
              <AppSelect v-model="settings.mapTheme" :options="themeOptions" aria-label="Map theme" @change="setBase(settings.mapTheme)" />
            </div>
            <div class="field">
              <span>Street View overlay</span>
              <AppSelect v-model="settings.coverage.enabled" :options="onOffOptions" aria-label="Street View overlay" @change="applyCoverage" />
            </div>
            <div class="nested" v-if="settings.coverage.enabled">
              <div class="field">
                <span>Coverage</span>
                <AppSelect v-model="settings.coverage.mode" :options="coverageModeOptions" aria-label="Coverage" @change="applyCoverage" />
              </div>
              <div class="field">
                <span>Color scheme</span>
                <AppSelect v-model="settings.coverage.colorScheme" :options="colorSchemeOptions" aria-label="Color scheme" @change="applyCoverage" />
              </div>
              <label class="check">
                <input type="checkbox" v-model="settings.coverage.blobby" @change="applyCoverage" />
                Blobby layer
              </label>
              <div class="field">
                <span>Opacity</span>
                <div class="pair">
                  <input type="range" min="0" max="1" step="0.05" v-model.number="settings.coverage.opacity" />
                  <span class="value">{{ Math.round(settings.coverage.opacity * 100) }}%</span>
                </div>
              </div>
            </div>
            <div class="field">
              <span>Notifications</span>
              <AppSelect v-model="settings.notification.enabled" :options="onOffOptions" aria-label="Notifications" @change="onNotificationToggle" />
            </div>
            <div class="nested" v-if="settings.notification.enabled">
              <label class="check"><input type="checkbox" v-model="settings.notification.anyLocation" /> First location in polygon</label>
              <label class="check"><input type="checkbox" v-model="settings.notification.anyNoBlueLine" /> First no-blue-line location</label>
              <label class="check"><input type="checkbox" v-model="settings.notification.onePolygonComplete" /> One polygon complete</label>
              <label class="check"><input type="checkbox" v-model="settings.notification.allPolygonsComplete" /> All polygons complete</label>
              <div class="field">
                <span>Send to</span>
                <AppSelect v-model="settings.notification.target" :options="notificationTargetOptions" aria-label="Send notifications to" @change="onNotificationToggle" />
              </div>
              <div class="field" v-if="isGoogle && settings.notification.target !== 'desktop'">
                <span>Webhook</span>
                <div class="pair">
                  <input :type="showWebhook ? 'text' : 'password'" v-model="settings.notification.discordWebhook" placeholder="Discord webhook URL" />
                  <button class="icon" type="button" @click="showWebhook = !showWebhook" :title="showWebhook ? 'Hide' : 'Show'">
                    {{ showWebhook ? '🙈' : '👁' }}
                  </button>
                </div>
              </div>
            </div>
            <div class="field" v-if="settings.provider === 'mapycz'">
              <span>Mapy.cz key</span>
              <input type="password" v-model="settings.apiKeys.mapycz" placeholder="API key" />
            </div>
          </div>
        </details>

        <details class="section" :open="openSections.areas" @toggle="onSectionToggle('areas', $event)">
          <summary>Selected areas <span class="badge">{{ polygons.length }}</span></summary>
          <div class="body">
            <div class="search-wrap">
              <input
                type="text"
                v-model="countryQuery"
                placeholder="Search country or territory…"
                :disabled="running"
                @focus="searchOpen = true"
                @input="searchOpen = true"
                @keydown.esc="countryQuery = ''"
              />
              <div class="search-results" v-if="countryQuery.trim() && searchOpen">
                <button v-for="c in countryMatches" :key="c.index" type="button" :disabled="running" @click="pickCountry(c.index)">
                  <span class="country-name">{{ c.name }}</span>
                  <span class="country-parent" v-if="c.country && c.country !== c.name">{{ c.country }}</span>
                </button>
                <div class="hint" v-if="!countryMatches.length">No matches</div>
              </div>
            </div>
            <div class="toolbar">
              <button class="tool primary" :disabled="running" @mousedown.prevent @click="toggleDraw">
                {{ drawing ? 'Finish drawing' : (editing ? 'Finish editing' : 'Draw') }}
              </button>
              <button v-if="drawing" class="tool icon-only" @mousedown.prevent @click="undoDrawPoint" :disabled="running || !drawPoints.length" title="Undo last point" aria-label="Undo last point">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 14 4 9l5-5" /><path d="M4 9h10a6 6 0 0 1 0 12h-3" /></svg>
              </button>
              <button v-if="drawing" class="tool icon-only" @mousedown.prevent @click="redoDrawPoint" :disabled="running || !redoDrawPoints.length" title="Redo last point" aria-label="Redo last point">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m15 14 5-5-5-5" /><path d="M20 9H10a6 6 0 0 0 0 12h3" /></svg>
              </button>
              <button v-if="editing" class="tool" :disabled="running" @mousedown.prevent @click="cancelEdit()">Cancel edit</button>
              <button class="tool" :disabled="running" @mousedown.prevent @click="importGeoJson">Import</button>
              <button class="tool" @mousedown.prevent @click="exportPolygons" :disabled="!hasCustomPolygons" title="Export drawn polygons as JSON">Export</button>
              <button class="tool danger" @mousedown.prevent @click="removeAllPolygons" :disabled="running || !polygons.length" title="Remove selected areas but keep their locations">Remove all</button>
            </div>

            <div class="empty-state" v-if="!polygons.length">
              <div class="empty-title">No areas selected</div>
              <div class="empty-text">Click a country on the map, search above, or draw your own polygon.</div>
            </div>

            <div class="area-list" v-else>
              <div class="area-card" v-for="p in polygons" :key="p.id">
                <div class="area-head">
                  <span class="area-flag" v-if="p.countryCode">
                    <img class="flag" :src="flagUrl(p.countryCode)" :alt="p.countryCode" @error="onFlagError" />
                    <span class="flag-code">{{ p.countryCode }}</span>
                  </span>
                  <span class="area-name" :class="{ locked: running }" :title="p.name" @click="!running && (p.id.startsWith('country-') ? pickCountry(Number(p.id.replace('country-',''))) : renamePolygon(p))">{{ p.name }}</span>
                </div>
                <div class="area-body">
                  <label class="goal-field">
                    <span>Goal</span>
                    <input type="number" min="0" v-model.number="p.nbNeeded" @change="onGoalChange(p)" />
                  </label>
                  <span class="area-count">{{ p.found.length }} / {{ p.nbNeeded }}</span>
                </div>
                <div class="area-actions">
                  <button class="chip" :disabled="running || !p.found.length" @click="askClearPolygonLocations(p)">Clear</button>
                  <button class="chip" v-if="!p.id.startsWith('country-')" :disabled="running" @click="askSavePolygon(p)">Save</button>
                  <button class="chip" v-if="!p.id.startsWith('country-')" :disabled="running" @click="startEdit(p)">Edit</button>
                  <button class="chip danger" :disabled="running" @click="removePolygon(p.id)">Remove</button>
                </div>
              </div>
            </div>
            <div class="actions" v-if="markers.length">
              <button class="danger clear-all" :disabled="running" @click="askClearAllLocations">Clear all locations</button>
            </div>
          </div>
        </details>

        <details class="section" :open="openSections.savedPolygons" @toggle="onSectionToggle('savedPolygons', $event)">
          <summary>Saved polygons <span class="badge">{{ savedPolygons.length }}</span></summary>
          <div class="body">
            <div class="search-wrap" v-if="savedPolygons.length">
              <input
                type="text"
                v-model="savedPolygonQuery"
                placeholder="Search saved polygons…"
                :disabled="running"
                @keydown.esc="savedPolygonQuery = ''"
              />
            </div>
            <div class="hint" v-if="!savedPolygons.length">No saved polygons yet. Draw or import one, then use Save.</div>
            <div class="area-list saved-list" v-else-if="filteredSavedPolygons.length">
              <div class="area-card saved-card" v-for="sp in filteredSavedPolygons" :key="sp.id">
                <div class="area-head">
                  <span class="area-name" :class="{ locked: running }" :title="sp.name" @click="!running && renameSavedPolygon(sp)">{{ sp.name }}</span>
                </div>
                <div class="area-actions">
                  <button class="chip" :disabled="running" @click="loadSavedPolygon(sp)">Load</button>
                  <button class="chip danger" :disabled="running" @click="askDeleteSavedPolygon(sp)">Delete</button>
                </div>
              </div>
            </div>
            <div class="hint" v-else>No matches</div>
          </div>
        </details>

        <details class="section" :open="openSections.exportAll" @toggle="onSectionToggle('exportAll', $event)">
          <summary>Export all <span class="badge">{{ markers.length }}</span></summary>
          <div class="body">
            <div class="actions">
              <button :disabled="!markers.length || copying" @click="copyMarkers(markers)">
                <span v-if="copying" class="btn-spinner" aria-hidden="true"></span>
                Copy JSON
              </button>
              <button :disabled="!markers.length" :title="markers.length ? exportFileName + '.json' : ''" @click="exportJson(markers)">JSON</button>
              <button :disabled="!markers.length" :title="markers.length ? exportFileName + '.csv' : ''" @click="exportCsv(markers)">CSV</button>
            </div>
          </div>
        </details>

        <div class="export-notice" v-if="exportNotice" aria-live="polite">{{ exportNotice }}</div>
      </div>

      <div class="column right">
        <div class="settings-panel" :inert="running" :class="{ locked: running }">
        <details class="section" :open="openSections.generator" @toggle="onSectionToggle('generator', $event)">
          <summary>Generator settings</summary>
          <div class="body">
            <div class="field">
              <span>Provider</span>
              <AppSelect v-model="settings.provider" :options="providerOptions" aria-label="Provider" @change="onProviderChange" />
            </div>
            <div class="field">
              <span>Pano ID</span>
              <AppSelect v-model="settings.panoId" :options="panoIdOptions" aria-label="Pano ID" />
            </div>
            <div class="field">
              <span>Strategy</span>
              <AppSelect v-model="settings.strategy" :options="strategyOptions" aria-label="Strategy" />
            </div>
            <div class="field">
              <span>Generators</span>
              <input type="number" min="1" max="10" v-model.number="settings.numOfGenerators" />
            </div>
            <div class="field">
              <span>Speed (attempts)</span>
              <input type="number" min="1" max="1000" v-model.number="settings.speed" />
            </div>
            <label class="check" title="Skip random points in open water using a bundled land mask">
              <input type="checkbox" v-model="settings.useLandMask" /> Skip ocean samples
            </label>
            <div class="field" v-if="radiusVisible">
              <span>Radius (m)</span>
              <input type="number" min="1" v-model.number="settings.radius" />
            </div>
            <label class="check"><input type="checkbox" v-model="settings.oneCountryAtATime" /> One country at a time</label>
            <label class="check"><input type="checkbox" v-model="settings.onlyCheckBlueLines" /> Only check areas with blue lines</label>
            <label class="check"><input type="checkbox" v-model="settings.disableCheckBlueLine" /> Disable no-blue-line check</label>
            <label class="check" v-if="!settings.rejectOfficial"><input type="checkbox" v-model="settings.findRegions" /> Minimum distance between locations</label>
            <div class="field" v-if="settings.findRegions">
              <span>Distance (km)</span>
              <input type="number" min="1" v-model.number="settings.regionRadius" />
            </div>
            <label class="check"><input type="checkbox" v-model="settings.tag" /> Auto-tag locations</label>
          </div>
        </details>

        <details class="section" :open="openSections.coverage" @toggle="onSectionToggle('coverage', $event)">
          <summary>Coverage settings</summary>
          <div class="body">
            <label class="check" v-if="!settings.rejectOfficial"><input type="checkbox" v-model="settings.rejectUnofficial" /> Reject unofficial</label>
            <label class="check" v-if="!settings.rejectUnofficial">
              <input type="checkbox" v-model="settings.findByAuthor.enabled" /> Find by author
            </label>
            <div class="nested" v-if="settings.findByAuthor.enabled && !settings.rejectUnofficial">
              <div class="field">
                <span>Include / exclude</span>
                <AppSelect v-model="settings.findByAuthor.filterType" :options="filterTypeOptions" aria-label="Author filter type" />
              </div>
              <input type="text" v-model.trim="settings.findByAuthor.author" placeholder="Author name" />
            </div>
            <label class="check"><input type="checkbox" v-model="settings.rejectOfficial" /> Find unofficial coverage</label>
            <label class="check" v-if="settings.rejectOfficial"><input type="checkbox" v-model="settings.findPhotospheres" /> Find photospheres only</label>
            <label class="check" v-if="settings.rejectOfficial"><input type="checkbox" v-model="settings.findDrones" /> Find drone photospheres only</label>
            <template v-if="settings.rejectUnofficial && !settings.rejectOfficial">
              <label class="check"><input type="checkbox" v-model="settings.rejectDateless" /> Reject locations without date</label>
              <label class="check" v-if="!settings.rejectDescription"><input type="checkbox" v-model="settings.rejectNoDescription" /> Reject locations without description</label>
              <label class="check" v-if="!settings.rejectOfficial"><input type="checkbox" v-model="settings.rejectRoadName" /> Reject locations with road name</label>
              <label class="check" v-if="isGoogle"><input type="checkbox" v-model="settings.rejectDescription" /> Find trekker coverage (Gen 3 only)</label>
              <label class="check" v-if="settings.provider === 'tencent'"><input type="checkbox" v-model="settings.findNightCoverage" /> Find night coverage</label>
              <label class="check"><input type="checkbox" v-model="settings.onlyOneInTimeframe" /> Only one panorama per location</label>
              <label class="check"><input type="checkbox" v-model="settings.checkLinks" /> Check linked panos</label>
              <label class="check" v-if="isGoogle"><input type="checkbox" v-model="settings.ignoreBadcam" /> Ignore BadCam</label>
              <template v-if="generationOptions.length">
                <label class="check"><input type="checkbox" v-model="generationEnabled" /> Find by generation</label>
                <div class="nested" v-if="generationEnabled">
                  <label class="check" v-for="item in generationOptions" :key="item.key">
                    <input type="checkbox" :checked="isGenerationChecked(item.key)" @change="setGenerationChecked(item.key, $event)" />
                    {{ item.label }}
                  </label>

                </div>
              </template>
            </template>

            <div class="field" v-if="!settings.selectMonths">
              <span>From</span>
              <input type="month" v-model="settings.fromDate" min="2007-01" />
            </div>
            <div class="field" v-if="!settings.selectMonths">
              <span>To</span>
              <input type="month" v-model="settings.toDate" min="2007-01" />
            </div>
            <label class="check"><input type="checkbox" v-model="settings.useSecondDateRange" /> Add second date range</label>
            <div class="nested" v-if="settings.useSecondDateRange">
              <div class="field" v-if="!settings.selectMonths">
                <span>From</span>
                <input type="month" v-model="settings.fromDate2" min="2007-01" />
              </div>
              <div class="field" v-if="!settings.selectMonths">
                <span>To</span>
                <input type="month" v-model="settings.toDate2" min="2007-01" />
              </div>
            </div>
            <label class="check" v-if="!settings.rejectOfficial"><input type="checkbox" v-model="settings.selectMonths" /> Filter by months</label>
            <div class="nested" v-if="settings.selectMonths">
              <div class="field">
                <span>From month</span>
                <AppSelect v-model="settings.fromMonth" :options="months" aria-label="From month" />
              </div>
              <div class="field">
                <span>To month</span>
                <AppSelect v-model="settings.toMonth" :options="months" aria-label="To month" />
              </div>
              <div class="field">
                <span>From year</span>
                <input type="number" min="2007" v-model.number="settings.fromYear" />
              </div>
              <div class="field">
                <span>To year</span>
                <input type="number" min="2007" v-model.number="settings.toYear" />
              </div>
            </div>
            <div v-if="!isGoogle">
              <label class="check"><input type="checkbox" v-model="settings.filterByMinutes.enabled" /> Filter by minutes</label>
              <div class="field" v-if="settings.filterByMinutes.enabled">
                <span>Range</span>
                <div class="pair">
                  <input type="number" min="0" max="1439" v-model.number="settings.filterByMinutes.range[0]" />
                  <input type="number" min="0" max="1439" v-model.number="settings.filterByMinutes.range[1]" />
                </div>
              </div>
            </div>
            <label class="check"><input type="checkbox" v-model="settings.checkAllDates" /> Check all dates</label>
            <label class="check" v-if="settings.rejectUnofficial && !settings.rejectOfficial">
              <input type="checkbox" v-model="settings.randomInTimeline" /> Choose random date in range
            </label>
          </div>
        </details>

        <details class="section" :open="openSections.mapMaking" @toggle="onSectionToggle('mapMaking', $event)">
          <summary>Map making settings</summary>
          <div class="body">
            <label class="check"><input type="checkbox" v-model="settings.searchInDescription.enabled" /> Search in panorama description</label>
            <div class="nested" v-if="settings.searchInDescription.enabled">
              <div class="field">
                <span>Include / exclude</span>
                <AppSelect v-model="settings.searchInDescription.filterType" :options="filterTypeOptions" aria-label="Description filter type" />
              </div>
              <input type="text" v-model.trim="settings.searchInDescription.searchTerms" placeholder="Terms, comma separated" />
              <div class="field">
                <span>Search mode</span>
                <AppSelect v-model="settings.searchInDescription.searchMode" :options="searchModeOptions" aria-label="Search mode" />
              </div>
            </div>
            <label class="check"><input type="checkbox" v-model="settings.filterByLinksLength.enabled" /> Filter by links length</label>
            <div class="field" v-if="settings.filterByLinksLength.enabled">
              <span>Range</span>
              <div class="pair">
                <input type="number" min="0" max="10" v-model.number="settings.filterByLinksLength.range[0]" />
                <input type="number" min="0" max="10" v-model.number="settings.filterByLinksLength.range[1]" />
              </div>
            </div>
            <label class="check" v-if="altitudeProviders.includes(settings.provider)">
              <input type="checkbox" v-model="settings.filterByAltitude.enabled" /> Filter by altitude
            </label>
            <div class="field" v-if="settings.filterByAltitude.enabled">
              <span>Meters</span>
              <div class="pair">
                <input type="number" min="-200" max="8848" v-model.number="settings.filterByAltitude.range[0]" />
                <input type="number" min="-200" max="8848" v-model.number="settings.filterByAltitude.range[1]" />
              </div>
            </div>
            <label class="check"><input type="checkbox" v-model="settings.getCurve" /> Find curve locations</label>
            <div class="field" v-if="settings.getCurve">
              <span>Min curve angle</span>
              <div class="pair">
                <input type="range" min="5" max="90" step="1" v-model.number="settings.minCurveAngle" />
                <span class="value">{{ settings.minCurveAngle }}°</span>
              </div>
            </div>

            <label class="check"><input type="checkbox" v-model="settings.heading.adjust" /> Set heading</label>
            <div class="nested" v-if="settings.heading.adjust">
              <label class="check"><input type="radio" value="link" v-model="settings.heading.reference" /> Along road</label>
              <label class="check"><input type="radio" value="forward" v-model="settings.heading.reference" /> To front of car</label>
              <label class="check"><input type="radio" value="backward" v-model="settings.heading.reference" /> To back of car</label>
              <div class="field">
                <span>Deviation</span>
                <div class="pair">
                  <input type="number" min="-180" max="180" v-model.number="settings.heading.range[0]" />
                  <input type="number" min="-180" max="180" v-model.number="settings.heading.range[1]" />
                </div>
              </div>
              <label class="check"><input type="checkbox" v-model="settings.heading.randomInRange" /> Random in range</label>
            </div>
            <label class="check"><input type="checkbox" v-model="settings.pitch.adjust" /> Set pitch</label>
            <div class="nested" v-if="settings.pitch.adjust">
              <div class="field">
                <span>Range</span>
                <div class="pair">
                  <input type="number" min="-90" max="90" v-model.number="settings.pitch.range[0]" />
                  <input type="number" min="-90" max="90" v-model.number="settings.pitch.range[1]" />
                </div>
              </div>
              <label class="check"><input type="checkbox" v-model="settings.pitch.randomInRange" /> Random in range</label>
            </div>
            <label class="check"><input type="checkbox" v-model="settings.zoom.adjust" /> Set zoom</label>
            <div class="nested" v-if="settings.zoom.adjust">
              <div class="field">
                <span>Range</span>
                <div class="pair">
                  <input type="number" min="0" max="4" step="1" v-model.number="settings.zoom.range[0]" />
                  <input type="number" min="0" max="4" step="1" v-model.number="settings.zoom.range[1]" />
                </div>
              </div>
              <label class="check"><input type="checkbox" v-model="settings.zoom.randomInRange" /> Random in range</label>
            </div>
          </div>
        </details>
        </div>

        <details class="section" :open="openSections.markers" @toggle="onSectionToggle('markers', $event)">
          <summary>Markers</summary>
          <div class="body">
            <label class="check" v-if="isGoogle"><input type="checkbox" v-model="settings.markers.noBlueLine" @change="refreshMarkerVisibility" /><span class="dot" style="background:#e412d2"></span> No blue line</label>
            <label class="check"><input type="checkbox" v-model="settings.markers.newRoad" @change="refreshMarkerVisibility" /><span class="dot" style="background:#ca283f"></span> New road</label>
            <label class="check"><input type="checkbox" v-model="settings.markers.gen4" @change="refreshMarkerVisibility" /><span class="dot" style="background:#2880ca"></span> {{ isGoogle ? 'Gen 4 update' : 'Update' }}</label>
            <label class="check" v-if="isGoogle"><input type="checkbox" v-model="settings.markers.gen2Or3" @change="refreshMarkerVisibility" /><span class="dot" style="background:#9a28ca"></span> Gen 2 or 3 update</label>
            <label class="check" v-if="isGoogle"><input type="checkbox" v-model="settings.markers.gen1" @change="refreshMarkerVisibility" /><span class="dot" style="background:#24ac20"></span> Gen 1 update</label>
            <label class="check"><input type="checkbox" v-model="markersVisible" @change="toggleMarkerLayer" /> Show pins on map</label>
            <label class="check" title="Group nearby pins by zoom; click a cluster to zoom in"><input type="checkbox" v-model="settings.markers.cluster" /> Cluster pins</label>
          </div>
        </details>

        <div class="run-row">
          <button class="big" :class="running ? 'stop-run' : 'start-run'" :disabled="!polygons.length" @click="toggleRun">
            {{ running ? (stopping ? 'Stopping…' : 'Stop generation') : 'Start generation' }}
          </button>
          <button class="big danger" :disabled="!markers.length" @click="resetGeneration">Reset</button>
        </div>
      </div>
    </div>

    <div class="statusbar" v-if="polygons.length">
      <span>{{ markers.length }} / {{ totalGoal }} locations</span>
    </div>
    <div class="zoom-indicator" :class="{ down: !polygons.length }">Zoom {{ currentZoom }}</div>

    <div v-if="running" class="running-indicator" aria-live="polite">
      <span class="spinner"></span>
      <span>{{ stopping ? 'Stopping…' : 'Generating' }} · {{ formatElapsed(runElapsed) }}</span>
    </div>

    <div v-if="confirmOpen" class="modal-backdrop" @click="cancelReset">
      <div class="modal" @click.stop>
        <div class="modal-title">Reset generation?</div>
        <div class="modal-body">This clears all found locations. Selected countries and their goals are kept. Settings are kept.</div>
        <div class="modal-actions">
          <button @click="cancelReset">Cancel</button>
          <button class="danger" @click="confirmReset">Reset</button>
        </div>
      </div>
    </div>

    <div v-if="clearAllOpen" class="modal-backdrop" @click="clearAllOpen = false">
      <div class="modal" @click.stop>
        <div class="modal-title">Clear all locations?</div>
        <div class="modal-body">This removes {{ locationCount(markers.length) }} from the map. Selected countries and their goals are kept.</div>
        <div class="modal-actions">
          <button @click="clearAllOpen = false">Cancel</button>
          <button class="danger" @click="confirmClearAllLocations">Clear</button>
        </div>
      </div>
    </div>

    <div v-if="clearPolyOpen" class="modal-backdrop" @click="cancelClearPolygonLocations">
      <div class="modal" @click.stop>
        <div class="modal-title">Clear locations?</div>
        <div class="modal-body">
          This removes {{ locationCount(polygonToClear?.found.length ?? 0) }} from <strong>{{ polygonToClear?.name }}</strong>. The area stays selected.
        </div>
        <div class="modal-actions">
          <button @click="cancelClearPolygonLocations">Cancel</button>
          <button class="danger" @click="confirmClearPolygonLocations">Clear</button>
        </div>
      </div>
    </div>

    <div v-if="polygonExportOpen" class="modal-backdrop" @click="cancelPolygonExport">
      <div class="modal export-modal" @click.stop>
        <div class="modal-title">Export polygons</div>
        <div class="modal-body">Select the polygons to export, then choose how they should be saved.</div>
        <div class="export-tools">
          <button @click="polygonExportSelection = customPolygons.map(p => p.id)">Select all</button>
          <button @click="polygonExportSelection = []">Clear</button>
        </div>
        <div class="export-list">
          <label class="check export-option" v-for="p in customPolygons" :key="p.id">
            <input type="checkbox" :value="p.id" v-model="polygonExportSelection" />
            <span class="export-swatch"></span>
            <span class="export-name" :title="p.name">{{ p.name }}</span>
          </label>
        </div>
        <div class="export-modes">
          <label class="check"><input type="radio" name="polygon-export-mode" v-model="polygonExportSeparate" :value="false" /> One JSON file</label>
          <label class="check"><input type="radio" name="polygon-export-mode" v-model="polygonExportSeparate" :value="true" /> Separate files in a folder</label>
        </div>
        <div class="modal-actions">
          <button @click="cancelPolygonExport">Cancel</button>
          <button class="primary" :disabled="!polygonExportSelection.length || exportingPolygons" @click="confirmPolygonExport">
            {{ exportingPolygons ? 'Saving…' : 'Export' }}
          </button>
        </div>
      </div>
    </div>
    </div>

    <div v-if="savePolyOpen" class="modal-backdrop" @click="cancelSavePolygon">
      <div class="modal" @click.stop>
        <div class="modal-title">Save polygon</div>
        <div class="modal-body">
          <input v-model="saveName" type="text" placeholder="Polygon name" @keydown.enter.prevent="confirmSavePolygon" />
          <div v-if="saveError" class="modal-error">{{ saveError }}</div>
        </div>
        <div class="modal-actions">
          <button @click="cancelSavePolygon">Cancel</button>
          <button class="primary" @click="confirmSavePolygon">Save</button>
        </div>
      </div>
    </div>

    <div v-if="renameOpen" class="modal-backdrop" @click="cancelRename">
      <div class="modal" @click.stop>
        <div class="modal-title">Rename polygon</div>
        <div class="modal-body">
          <input v-model="renameName" type="text" placeholder="Polygon name" @keydown.enter.prevent="confirmRename" />
          <div v-if="renameError" class="modal-error">{{ renameError }}</div>
        </div>
        <div class="modal-actions">
          <button @click="cancelRename">Cancel</button>
          <button class="primary" @click="confirmRename">Rename</button>
        </div>
      </div>
    </div>

    <div v-if="deleteSavedOpen" class="modal-backdrop" @click="cancelDeleteSavedPolygon">
      <div class="modal" @click.stop>
        <div class="modal-title">Delete saved polygon?</div>
        <div class="modal-body">
          This removes <strong>{{ savedPolygonToDelete?.name }}</strong> from your saved polygons. It does not affect polygons currently on the map.
        </div>
        <div class="modal-actions">
          <button @click="cancelDeleteSavedPolygon">Cancel</button>
          <button class="danger" @click="confirmDeleteSavedPolygon">Delete</button>
        </div>
      </div>
    </div>

    <div v-if="bookmarkNameOpen" class="modal-backdrop" @click="cancelBookmarkPrompt">
      <div class="modal" @click.stop>
        <div class="modal-title">Save settings bookmark</div>
        <div class="modal-body">
          <input v-model="bookmarkName" type="text" placeholder="Bookmark name" @keydown.enter.prevent="saveBookmark" />
          <div v-if="bookmarkNameError" class="modal-error">{{ bookmarkNameError }}</div>
        </div>
        <div class="modal-actions">
          <button @click="cancelBookmarkPrompt">Cancel</button>
          <button class="primary" @click="saveBookmark">Save</button>
        </div>
      </div>
    </div>

    <div v-if="bookmarkDeleteOpen" class="modal-backdrop" @click="cancelDeleteBookmark">
      <div class="modal" @click.stop>
        <div class="modal-title">Delete bookmark?</div>
        <div class="modal-body">This removes <strong>{{ bookmarkToDelete?.name }}</strong> from your saved settings bookmarks.</div>
        <div class="modal-actions">
          <button @click="cancelDeleteBookmark">Cancel</button>
          <button class="danger" @click="confirmDeleteBookmark">Delete</button>
        </div>
      </div>
    </div>

    <div
      v-if="bookmarkMenu"
      class="context-menu"
      :style="{ left: bookmarkMenu.x + 'px', top: bookmarkMenu.y + 'px' }"
      @click.stop
    >
      <button class="context-menu-item danger" @click="(() => { const b = bookmarks.find(x => x.id === bookmarkMenu!.id); if (b) askDeleteBookmark(b) })()">Delete</button>
    </div>


  </div>
</template>

<script setup lang="ts">
import { computed, markRaw, onBeforeUnmount, onMounted, ref, shallowRef, toRaw, watch } from 'vue'
import L from 'leaflet'
import AppSelect from './components/AppSelect.vue'
import type { SelectOption, SelectValue } from './components/select'
import { invoke } from '@tauri-apps/api/core'
import { join as joinPath } from '@tauri-apps/api/path'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog'
import { openUrl } from '@tauri-apps/plugin-opener'
import { check } from '@tauri-apps/plugin-updater'
import { relaunch } from '@tauri-apps/plugin-process'
import versionJson from '../version.json'
import {
  isPermissionGranted as notificationGranted,
  requestPermission as requestNotificationPermission,
} from '@tauri-apps/plugin-notification'
import type { Marker, PanoDotTile, Polygon, Settings } from './types'
import { loadSettings, saveSettings, mergeSettings, defaultSettings } from './settings'
import {
  COLOR_SCHEMES,
  GOOGLE_LABELS,
  GOOGLE_LABELS_SATELLITE,
  GOOGLE_ROADMAP,
  GOOGLE_SATELLITE,
  GOOGLE_TERRAIN,
  streetViewUrl,
} from './constants'
import {
  GOOGLE_LABELS_AUBERGINE,
  GOOGLE_LABELS_CLASSIC,
  GOOGLE_LABELS_DARK,
  GOOGLE_LABELS_NIGHT,
  GOOGLE_LABELS_RETRO,
  GOOGLE_ROADMAP_AUBERGINE,
  GOOGLE_ROADMAP_CLASSIC,
  GOOGLE_ROADMAP_DARK,
  GOOGLE_ROADMAP_NIGHT,
  GOOGLE_ROADMAP_RETRO,
} from './google-themes'

type MarkerRecord = Marker & { polygonId?: string; areaName?: string }

interface WorkspaceTab {
  id: string
  name: string
  settings: Settings
  polygons: Polygon[]
  markers: MarkerRecord[]
  orphanMarkers: MarkerRecord[]
  running: boolean
  stopping: boolean
  status: string
  runElapsed: number
  runStartedAt: number
}

interface SettingsBookmark {
  id: string
  name: string
  settings: Settings
}

const TABS_KEY = 'mg:tabs'
const ACTIVE_TAB_KEY = 'mg:active-tab'
const BOOKMARKS_KEY = 'mg:settings-bookmarks'
const MAX_TABS = 5

function clone<T>(v: T): T {
  return JSON.parse(JSON.stringify(v))
}

function createTab(name = 'Custom generation', baseSettings?: Settings): WorkspaceTab {
  return {
    id: (crypto.randomUUID ? crypto.randomUUID() : Math.random().toString(36).slice(2)),
    name,
    settings: clone(baseSettings ?? loadSettings()),
    polygons: [],
    markers: [],
    orphanMarkers: [],
    running: false,
    stopping: false,
    status: 'Ready',
    runElapsed: 0,
    runStartedAt: 0,
  }
}

function selectOptions<T extends SelectValue>(options: SelectOption<T>[]): SelectOption<T>[] {
  return options
}

const appVersion = versionJson.version

const providers = [
  'google', 'googleZoom', 'apple', 'yandex', 'bing', 'naver', 'mapillary',
  'baidu', 'tencent', 'kakao', 'mapycz', 'openmap', 'asig', 'ja', 'vegbilder',
]
const providerNames: Record<string, string> = {
  google: 'Google', googleZoom: 'Google (zoom)', apple: 'Apple', yandex: 'Yandex',
  bing: 'Bing', naver: 'Naver', mapillary: 'Mapillary', baidu: 'Baidu',
  tencent: 'Tencent', kakao: 'Kakao', mapycz: 'Mapy.cz', openmap: 'OpenMap',
  asig: 'ASIG', ja: 'Já', vegbilder: 'Vegbilder',
}
const altitudeProviders = ['google', 'googleZoom', 'bing', 'naver', 'mapillary', 'baidu', 'mapycz', 'asig', 'tencent']
const PANO_DOTS_ZOOM = 17
const PANO_DOT_TILE_ZOOM = 17
const CLUSTER_PIXEL_SIZE = 48
const CLUSTER_ZOOM_STEP = 2
const months = selectOptions([
  { value: '01', label: 'January' }, { value: '02', label: 'February' },
  { value: '03', label: 'March' }, { value: '04', label: 'April' },
  { value: '05', label: 'May' }, { value: '06', label: 'June' },
  { value: '07', label: 'July' }, { value: '08', label: 'August' },
  { value: '09', label: 'September' }, { value: '10', label: 'October' },
  { value: '11', label: 'November' }, { value: '12', label: 'December' },
])
const themeOptions = selectOptions([
  { value: 'default', label: 'Default' }, { value: 'dark', label: 'Dark' },
  { value: 'night', label: 'Night' }, { value: 'classic', label: 'Classic' },
  { value: 'retro', label: 'Retro' }, { value: 'aubergine', label: 'Aubergine' },
  { value: 'satellite', label: 'Satellite' }, { value: 'terrain', label: 'Terrain' },
  { value: 'carto', label: 'Carto' }, { value: 'osm', label: 'OSM' },
])
const onOffOptions = selectOptions([
  { value: true, label: 'On' }, { value: false, label: 'Off' },
])
const coverageModeOptions = selectOptions([
  { value: 'official', label: 'Official' },
  { value: 'unofficial', label: 'Unofficial' },
  { value: 'all', label: 'All' },
])
const panoIdOptions = selectOptions([
  { value: 'enable', label: 'Enable' },
  { value: 'disable', label: 'Disable' },
  { value: 'prefix', label: 'Prefix' },
])
const strategyOptions = selectOptions([
  { value: 'random', label: 'Random' }, { value: 'grid', label: 'Grid' },
])
const filterTypeOptions = selectOptions([
  { value: 'include', label: 'include' }, { value: 'exclude', label: 'exclude' },
])
const searchModeOptions = selectOptions([
  { value: 'contains', label: 'contains' },
  { value: 'fullword', label: 'fullword' },
  { value: 'sectionmatch', label: 'sectionmatch' },
  { value: 'startswith', label: 'startswith' },
  { value: 'endswith', label: 'endswith' },
])
const colorSchemeOptions = computed(() => Object.entries(COLOR_SCHEMES).map(([name, colors]) => ({
  value: name,
  label: name.replaceAll('_', ' '),
  colors,
})))
const providerOptions = computed(() => selectOptions(
  providers.map(provider => ({ value: provider, label: providerLabel(provider) })),
))

const tabs = ref<WorkspaceTab[]>([createTab('Custom generation')])
const activeTabId = ref(tabs.value[0].id)
const activeTab = computed(() => tabs.value.find(t => t.id === activeTabId.value) || tabs.value[0])

const settings = ref<Settings>(clone(tabs.value[0].settings))
const polygons = ref<Polygon[]>([])
const markers = ref<MarkerRecord[]>([])
/** Locations kept after their area was removed; still exported and shown on the map. */
const orphanMarkers = ref<MarkerRecord[]>([])
const running = ref(false)
const stopping = ref(false)
const runElapsed = ref(0)
/** Marks the live page so a reload can be recognised as a refresh. */
const SESSION_KEY = 'mg:session'
/** Tracks whether the previous app session ended cleanly (survives a kill). */
const CLEAN_EXIT_KEY = 'mg:clean-exit'
const POLYGONS_KEY = 'mg:polygons'
const SAVED_POLYGONS_KEY = 'mg:saved-polygons'
const ORPHAN_LOCATIONS_KEY = 'mg:locations'
const TABS_STORE_KEY = TABS_KEY
let runStartedAt = 0
let elapsedTimer: number | undefined
const status = ref('Ready')

const bookmarks = ref<SettingsBookmark[]>([])
const bookmarkNameOpen = ref(false)
const bookmarkName = ref('')
const bookmarkNameError = ref('')
const bookmarkDeleteOpen = ref(false)
const bookmarkToDelete = ref<SettingsBookmark | null>(null)
const bookmarkMenu = ref<{ id: string; x: number; y: number } | null>(null)

/**
 * Each tab owns its own objects, so switching only swaps references. Deep
 * cloning here copied every location twice per tab switch and once per save,
 * which is what made long runs stall.
 */
function syncRefsToTab(tab: WorkspaceTab = activeTab.value) {
  tab.settings = settings.value
  tab.polygons = polygons.value
  tab.markers = markers.value
  tab.orphanMarkers = orphanMarkers.value
  tab.running = running.value
  tab.stopping = stopping.value
  tab.status = status.value
  tab.runElapsed = runElapsed.value
  tab.runStartedAt = runStartedAt
}

function loadTabIntoRefs(tab: WorkspaceTab) {
  settings.value = tab.settings
  polygons.value = tab.polygons
  markers.value = tab.markers
  orphanMarkers.value = tab.orphanMarkers
  running.value = tab.running
  stopping.value = tab.stopping
  status.value = tab.status
  runElapsed.value = tab.runElapsed
  runStartedAt = tab.runStartedAt
}

let tabsPersistTimer: number | undefined

/**
 * Only the tab layout and its settings survive a restart: closing the window
 * discards every location (see endSession), so storing the marker lists here
 * would burn time and localStorage quota on data that is never read back.
 */
function persistTabs(immediate = false) {
  if (immediate) {
    if (tabsPersistTimer) {
      window.clearTimeout(tabsPersistTimer)
      tabsPersistTimer = undefined
    }
    writeTabs()
    return
  }
  // Generation touches the state many times per second; one write is enough.
  if (tabsPersistTimer) return
  tabsPersistTimer = window.setTimeout(() => {
    tabsPersistTimer = undefined
    writeTabs()
  }, 800)
}

function writeTabs() {
  try {
    syncRefsToTab()
    const snapshot = tabs.value.map(tab => ({ id: tab.id, name: tab.name, settings: tab.settings }))
    localStorage.setItem(TABS_STORE_KEY, JSON.stringify(snapshot))
    localStorage.setItem(ACTIVE_TAB_KEY, activeTabId.value)
  } catch {}
}

function loadTabsFromStorage(): boolean {
  try {
    const raw = localStorage.getItem(TABS_STORE_KEY)
    if (!raw) return false
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed) || !parsed.length) return false
    const loaded: WorkspaceTab[] = parsed.slice(0, MAX_TABS).map((t: any, i: number) => ({
      id: String(t.id || (crypto.randomUUID ? crypto.randomUUID() : Math.random().toString(36).slice(2))),
      name: String(t.name || (i === 0 ? 'Custom generation' : `Tab ${i + 1}`)),
      settings: mergeSettings(clone(defaultSettings), t.settings || loadSettings()),
      polygons: Array.isArray(t.polygons) ? t.polygons : [],
      markers: Array.isArray(t.markers) ? t.markers : [],
      orphanMarkers: Array.isArray(t.orphanMarkers) ? t.orphanMarkers : [],
      running: false,
      stopping: false,
      status: 'Ready',
      runElapsed: 0,
      runStartedAt: 0,
    }))
    tabs.value = loaded
    const savedActive = localStorage.getItem(ACTIVE_TAB_KEY)
    activeTabId.value = loaded.find(t => t.id === savedActive)?.id || loaded[0].id
    loadTabIntoRefs(activeTab.value)
    return true
  } catch {
    return false
  }
}

function loadBookmarks() {
  try {
    const raw = localStorage.getItem(BOOKMARKS_KEY)
    if (!raw) return
    const parsed = JSON.parse(raw)
    if (Array.isArray(parsed)) {
      bookmarks.value = parsed.map((b: any) => ({
        id: String(b.id || Math.random().toString(36).slice(2)),
        name: String(b.name || 'Bookmark'),
        settings: mergeSettings(clone(defaultSettings), b.settings || {}),
      }))
    }
  } catch {}
}

function persistBookmarks() {
  try { localStorage.setItem(BOOKMARKS_KEY, JSON.stringify(bookmarks.value)) } catch {}
}

const SECTIONS_KEY = 'mg:open-sections'
const sectionDefaults: Record<string, boolean> = {
  general: true,
  areas: true,
  savedPolygons: true,
  exportAll: true,
  generator: true,
  coverage: true,
  mapMaking: false,
  markers: true,
}
function readOpenSections(): Record<string, boolean> {
  try {
    const raw = localStorage.getItem(SECTIONS_KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
        return { ...sectionDefaults, ...parsed }
      }
    }
  } catch {}
  return { ...sectionDefaults }
}
const openSections = ref<Record<string, boolean>>(readOpenSections())
function onSectionToggle(key: string, event: Event) {
  const target = event.target as HTMLDetailsElement | null
  if (!target) return
  openSections.value[key] = target.open
  try { localStorage.setItem(SECTIONS_KEY, JSON.stringify(openSections.value)) } catch {}
}

function clearMapVisuals() {
  seenMarkers.clear()
  markerLayers.length = 0
  markerLayer.clearLayers()
  clusterLayer.clearLayers()
  removeEmptyMarkerRenderer()
  customLayer.clearLayers()
  drawMarkers.value.forEach(m => { try { map.removeLayer(m as any) } catch {} })
  drawMarkers.value = []
  drawPoints.value = []
  if (drawLine.value) { try { map.removeLayer(drawLine.value as any) } catch {}; drawLine.value = null }
  if (drawPreviewLine.value) { try { map.removeLayer(drawPreviewLine.value as any) } catch {}; drawPreviewLine.value = null }
  if (editing.value) cancelEdit(false)
  refreshCountryStyles()
}

function rebuildMapForActiveTab() {
  clearMapVisuals()
  for (const polygon of polygons.value) {
    if (!polygon.id?.startsWith('country-')) addCustomLayer(polygon)
  }
  for (const marker of markers.value) {
    seenMarkers.add(`${marker.panoId ?? ''}|${marker.source ?? ''}`)
  }
  buildMarkerLayers()
  refreshCountryStyles()
  setBase(settings.value.mapTheme || 'default')
  applyCoverage()
  if (settings.value.markers.cluster) rebuildClusters()
  else refreshMarkerVisibility()
}

function switchTab(id: string) {
  if (id === activeTabId.value) return
  const target = tabs.value.find(t => t.id === id)
  if (!target) return
  if (drawing.value) cancelDrawing()
  if (editing.value) cancelEdit(false)
  stopElapsedTimer()
  syncRefsToTab()
  activeTabId.value = id
  loadTabIntoRefs(target)
  rebuildMapForActiveTab()
  if (target.running && !target.stopping) {
    runStartedAt = target.runStartedAt || (performance.now() - (target.runElapsed || 0) * 1000)
    startElapsedTimer()
  }
  persistTabs()
}

function addTab() {
  if (tabs.value.length >= MAX_TABS) {
    status.value = `Maximum ${MAX_TABS} tabs`
    return
  }
  syncRefsToTab()
  const tab = createTab('Custom generation', clone(settings.value))
  tab.settings = clone(settings.value)
  tabs.value.push(tab)
  activeTabId.value = tab.id
  loadTabIntoRefs(tab)
  rebuildMapForActiveTab()
  persistTabs()
}

async function closeTab(id: string) {
  const idx = tabs.value.findIndex(t => t.id === id)
  if (idx < 0) return
  const tab = tabs.value[idx]
  if (tab.running) {
    try { await invoke('stop_generation', { tabId: tab.id }) } catch {}
  }
  if (tabs.value.length === 1) {
    const fresh = createTab('Custom generation', clone(loadSettings()))
    tabs.value = [fresh]
    activeTabId.value = fresh.id
    loadTabIntoRefs(fresh)
    rebuildMapForActiveTab()
    persistTabs()
    return
  }
  const wasActive = id === activeTabId.value
  tabs.value.splice(idx, 1)
  if (wasActive) {
    const next = tabs.value[Math.max(0, idx - 1)]
    activeTabId.value = next.id
    loadTabIntoRefs(next)
    rebuildMapForActiveTab()
  }
  persistTabs()
}

function normalizedSettings(v: Settings) {
  return JSON.stringify(mergeSettings(clone(defaultSettings), clone(v)))
}
/** Re-normalising every bookmark on every render of the tab bar was costly. */
const bookmarkKeys = computed(() =>
  bookmarks.value.map(bookmark => ({ name: bookmark.name, key: normalizedSettings(bookmark.settings) }))
)

function matchingBookmarkName(settingsValue: Settings): string | null {
  const keys = bookmarkKeys.value
  if (!keys.length) return null
  const n = normalizedSettings(settingsValue)
  return keys.find(bookmark => bookmark.key === n)?.name ?? null
}
function displayTabName(tab: WorkspaceTab): string {
  const settingsValue = tab.id === activeTabId.value ? settings.value : tab.settings
  return matchingBookmarkName(settingsValue) || tab.name || 'Custom generation'
}

function openBookmarkPrompt() {
  bookmarkName.value = ''
  bookmarkNameError.value = ''
  bookmarkNameOpen.value = true
}
function cancelBookmarkPrompt() { bookmarkNameOpen.value = false; bookmarkNameError.value = '' }
function saveBookmark() {
  const name = bookmarkName.value.trim()
  if (!name) { bookmarkNameError.value = 'Name is required'; return }
  bookmarks.value.push({ id: (crypto.randomUUID ? crypto.randomUUID() : Math.random().toString(36).slice(2)), name, settings: clone(settings.value) })
  persistBookmarks()
  bookmarkNameOpen.value = false
  status.value = `Saved bookmark "${name}"`
}
function applyBookmark(bookmark: SettingsBookmark) {
  settings.value = mergeSettings(clone(defaultSettings), clone(bookmark.settings))
  syncRefsToTab()
  saveSettings(settings.value)
  persistTabs()
  status.value = `Loaded bookmark "${bookmark.name}"`
}
/** Middle-click opens the bookmark's settings in a separate tab. */
function openBookmarkInNewTab(bookmark: SettingsBookmark) {
  if (tabs.value.length >= MAX_TABS) {
    status.value = `Maximum ${MAX_TABS} tabs`
    return
  }
  const settingsForTab = mergeSettings(clone(defaultSettings), clone(bookmark.settings))
  syncRefsToTab()
  const tab = createTab(bookmark.name, settingsForTab)
  tabs.value.push(tab)
  activeTabId.value = tab.id
  loadTabIntoRefs(tab)
  rebuildMapForActiveTab()
  persistTabs()
  status.value = `Opened "${bookmark.name}" in a new tab`
}

function onBookmarkAuxClick(event: MouseEvent, bookmark: SettingsBookmark) {
  if (event.button !== 1) return
  event.preventDefault()
  openBookmarkInNewTab(bookmark)
}

function onBookmarkContextMenu(event: MouseEvent, bookmark: SettingsBookmark) {
  event.preventDefault()
  bookmarkMenu.value = { id: bookmark.id, x: event.clientX, y: event.clientY }
}
function closeBookmarkMenu() { bookmarkMenu.value = null }
function askDeleteBookmark(bookmark: SettingsBookmark) {
  bookmarkMenu.value = null
  bookmarkToDelete.value = bookmark
  bookmarkDeleteOpen.value = true
}
function cancelDeleteBookmark() { bookmarkDeleteOpen.value = false; bookmarkToDelete.value = null }
function confirmDeleteBookmark() {
  if (!bookmarkToDelete.value) return
  bookmarks.value = bookmarks.value.filter(b => b.id !== bookmarkToDelete.value!.id)
  persistBookmarks()
  bookmarkDeleteOpen.value = false
  bookmarkToDelete.value = null
}
const drawing = ref(false)
// Leaflet layers must stay raw: Vue's deep proxies break their internal
// identity checks and they stop following zoom/pan.
interface EditHandle {
  marker: L.Marker
  latlng: L.LatLng
}

const drawPoints = shallowRef<L.LatLng[]>([])
const redoDrawPoints = shallowRef<L.LatLng[]>([])
const drawLine = shallowRef<L.Polyline | null>(null)
const drawPreviewLine = shallowRef<L.Polyline | null>(null)
const drawMarkers = shallowRef<L.CircleMarker[]>([])
const editing = ref<Polygon | null>(null)
const editHandles = shallowRef<EditHandle[]>([])
const editPoints = shallowRef<L.LatLng[]>([])
const editLine = shallowRef<L.Polygon | null>(null)
const edgeHandle = shallowRef<L.Marker | null>(null)
const currentZoom = ref(3)
const countryQuery = ref('')
const countryFeatures = ref<any[]>([])
const countryLayers = new Map<number, L.GeoJSON>()
const searchOpen = ref(true)
const updateAvailable = ref(false)
const updateVersion = ref('')
const showWebhook = ref(false)
const markersVisible = ref(true)
const totalGoal = computed(() =>
  polygons.value.reduce((sum, polygon) => sum + (Number(polygon.nbNeeded) || 0), 0) + orphanMarkers.value.length
)
const customPolygons = computed(() => polygons.value.filter(polygon => !polygon.id.startsWith('country-')))
const hasCustomPolygons = computed(() => customPolygons.value.length > 0)
let updateHandle: any = null
let drawCursor: L.LatLng | null = null
let drawFrame = 0
let pendingDrawPoint: { x: number; y: number } | null = null
let edgeHoverFrame = 0
let pendingEdgePoint: { x: number; y: number } | null = null
let edgeInsertIndex = -1
let edgeLatlng: L.LatLng | null = null
let edgeAddedHandle: EditHandle | null = null
let edgeDragging = false
const updating = ref(false)
const updateProgress = ref(-1)
const updateError = ref('')

const isGoogle = computed(() => settings.value.provider.includes('google'))
const notificationTargetOptions = computed(() => selectOptions([
  { value: 'desktop', label: 'Desktop' },
  { value: 'discord', label: 'Discord', disabled: !isGoogle.value },
  { value: 'both', label: 'Both', disabled: !isGoogle.value },
]))
const radiusVisible = computed(() => !['apple', 'naver', 'yandex', 'googleZoom'].includes(settings.value.provider))

let map: L.Map
let markerLayer: L.LayerGroup
let clusterLayer: L.LayerGroup
let clusterTimer: number | undefined
let clusterDirty = false
let customLayer: L.LayerGroup
let panoDotLayer: L.LayerGroup
// Markers and drawn overlays use SVG renderers: a Canvas renderer fills the
// whole pane and swallows every map click, which made country selection stop
// working as soon as one marker existed.
let markerRenderer: L.SVG
let customRenderer: L.SVG
let drawRenderer: L.SVG
let panoRenderer: L.SVG
let countryLayer: L.GeoJSON | null = null
let activeBase: L.Layer | null = null
let activeLabels: L.Layer | null = null
let coverageLayer: L.TileLayer | null = null
// base cache no longer used
const markerLayers: Array<{ marker: MarkerRecord; layer: L.CircleMarker }> = []
const panoDotTiles = new Map<string, PanoDotTile['dots']>()
/** Bounded so panning across a country does not keep every tile's dots forever. */
const PANO_DOT_TILE_LIMIT = 256
const panoDotFetching = new Set<string>()
const seenMarkers = new Set<string>()

/**
 * A background tab only needs a membership test, so its id set is built once
 * per location array instead of being rebuilt for every incoming location.
 */
const tabSeenCache = new WeakMap<Array<{ panoId?: string; source?: string }>, Set<string>>()

function seenForTab(list: Array<{ panoId?: string; source?: string }>): Set<string> {
  let set = tabSeenCache.get(list)
  if (!set) {
    set = new Set(list.map(marker => `${marker.panoId ?? ''}|${marker.source ?? ''}`))
    tabSeenCache.set(list, set)
  }
  return set
}
const unlisteners: Array<() => void> = []
let unlistenClose: (() => void) | undefined

const generationDefinitions: Record<string, Array<{ key: string; label: string }>> = {
  google: [
    { key: '1', label: 'Gen 1' },
    { key: '2', label: 'Gen 2' },
    { key: '3', label: 'Gen 3' },
    { key: '23', label: 'Gen 2 & 3' },
    { key: '4', label: 'Gen 4' },
    { key: 'badcam', label: 'BadCam' },
  ],
  apple: [
    { key: 'bigcam', label: 'Big camera' },
    { key: 'smallcam', label: 'Small camera' },
    { key: 'backpack', label: 'Backpack' },
  ],
  bing: [
    { key: '3', label: 'TomTom' },
    { key: '4', label: 'Bing' },
    { key: '5', label: 'Bing 5' },
  ],
  naver: [
    { key: '1', label: 'Drone' },
    { key: '3', label: 'Gen 2' },
    { key: '4', label: 'Gen 1' },
    { key: '13', label: 'Trekker' },
    { key: '15', label: 'Gen 3 (3D)' },
  ],
  yandex: [
    { key: '1', label: 'Gen 1' },
    { key: '2', label: 'Gen 2' },
    { key: 'trekker', label: 'Trekker' },
  ],
  mapillary: [
    { key: '1', label: 'Panorama' },
    { key: '2', label: 'Photo' },
  ],
}

const generationProviderKey = computed(() =>
  settings.value.provider === 'googleZoom' ? 'google' : settings.value.provider,
)
const generationOptions = computed(() => generationDefinitions[generationProviderKey.value] || [])
const generationEnabled = computed({
  get: () => !!settings.value.findByGeneration?.enabled,
  set: (value: boolean) => {
    if (!settings.value.findByGeneration) settings.value.findByGeneration = {}
    settings.value.findByGeneration.enabled = value
  },
})

const countryMatches = computed(() => {
  const query = countryQuery.value.trim().toLowerCase()
  if (!query) return []
  return countryFeatures.value
    .map((feature, index) => ({
      index,
      code: String(feature.properties?.code || ''),
      name: String(feature.properties?.name || ''),
      country: String(feature.properties?.country || ''),
    }))
    .filter(country => country.name.toLowerCase().includes(query) || country.country.toLowerCase().includes(query))
    .sort((a, b) => a.name.localeCompare(b.name))
    .slice(0, 14)
})

watch(settings, value => { saveSettings(value); persistTabs() }, { deep: true })
watch(() => settings.value.rejectOfficial, enabled => {
  if (!enabled) return
  if (settings.value.rejectUnofficial) settings.value.rejectUnofficial = false
  // The month filter is hidden while finding unofficial coverage.
  if (settings.value.selectMonths) settings.value.selectMonths = false
}, { immediate: true })
watch(() => settings.value.markers.cluster, enabled => {
  if (!map || !clusterLayer) return
  cancelClusterRebuild()
  if (enabled) {
    markerLayer.clearLayers()
    removeEmptyMarkerRenderer()
    rebuildClusters()
  } else {
    clusterLayer.clearLayers()
    refreshMarkerVisibility()
  }
})
watch([drawing, editing], () => {
  if (!map || !clusterLayer) return
  if (drawing.value || editing.value) {
    cancelClusterRebuild()
    clusterLayer.clearLayers()
  } else if (settings.value.markers.cluster) {
    scheduleClusterRebuild()
  }
})
watch(isGoogle, google => {
  if (!google && settings.value.notification.target !== 'desktop') settings.value.notification.target = 'desktop'
})
watch(() => polygons.value.map(p => p.id).join(','), refreshCountryStyles)
watch(() => settings.value.coverage.opacity, value => { if (coverageLayer) coverageLayer.setOpacity(value) })

onMounted(async () => {
  // sessionStorage survives a refresh but not a relaunch, which is how a
  // refresh is told apart from a normal start. Refreshing behaves exactly like
  // Reset: the previous run is discarded instead of being picked back up.
  const refreshed = sessionStorage.getItem(SESSION_KEY) === '1'
  sessionStorage.setItem(SESSION_KEY, '1')
  // A killed process cannot run its exit handlers, so remember whether the
  // previous session closed cleanly before marking this one as in progress.
  const cleanExit = localStorage.getItem(CLEAN_EXIT_KEY) === '1'
  try {
    localStorage.setItem(CLEAN_EXIT_KEY, '0')
  } catch {}

  // A refresh recreates the page but not the backend, so a run from the
  // previous page can still be going. Stop it before anything else.
  try {
    await invoke('stop_generation')
  } catch (error) {
    console.warn('stop on load failed', error)
  }

  map = L.map('map', {
    minZoom: 2,
    maxZoom: 20,
    zoomControl: false,
    attributionControl: false,
    preferCanvas: true,
    worldCopyJump: true,
  }).setView([28, 12], 3)

  L.control.zoom({ position: 'bottomright' }).addTo(map)
  map.createPane('countriesPane')
  map.getPane('countriesPane')!.style.zIndex = '350'
  map.createPane('customPane')
  map.getPane('customPane')!.style.zIndex = '360'
  // Drawn borders are non-interactive; let clicks through to country borders.
  map.getPane('customPane')!.style.pointerEvents = 'none'
  map.createPane('panoPointsPane')
  map.getPane('panoPointsPane')!.style.zIndex = '640'
  // The dots are non-interactive; never let their layer eat map clicks.
  map.getPane('panoPointsPane')!.style.pointerEvents = 'none'
  map.createPane('clusterPane')
  map.getPane('clusterPane')!.style.zIndex = '640'
  map.createPane('markersPane')
  map.getPane('markersPane')!.style.zIndex = '660'
  map.createPane('drawPane')
  map.getPane('drawPane')!.style.zIndex = '670'

  // Canvas rendering keeps thousands of pins cheap; SVG chokes on large sets.
  markerRenderer = L.canvas({ pane: 'markersPane' })
  customRenderer = L.svg({ pane: 'customPane' })
  // Draw vertices use their own SVG renderer: it never gets removed after a
  // polygon is finished, so the next drawing still shows every point.
  drawRenderer = L.svg({ pane: 'drawPane' })
  drawRenderer.addTo(map)
  panoRenderer = L.svg({ pane: 'panoPointsPane' })
  markerLayer = L.layerGroup().addTo(map)
  clusterLayer = L.layerGroup().addTo(map)
  customLayer = L.layerGroup().addTo(map)
  panoDotLayer = L.layerGroup().addTo(map)

  setBase(settings.value.mapTheme || 'default')
  applyCoverage()
  map.on('zoomend', () => {
    currentZoom.value = map.getZoom()
    void refreshPanoDots()
    if (settings.value.markers.cluster) rebuildClusters()
  })
  map.on('moveend', () => { void refreshPanoDots() })
  map.on('click', onMapClick)
  map.on('dblclick', onDblClick)
  const mapContainer = map.getContainer()
  mapContainer.addEventListener('mousemove', onDrawMouseMove)
  mapContainer.addEventListener('mousemove', onEditMouseMove)
  unlisteners.push(() => {
    mapContainer.removeEventListener('mousemove', onDrawMouseMove)
    mapContainer.removeEventListener('mousemove', onEditMouseMove)
    if (drawFrame) cancelAnimationFrame(drawFrame)
    if (edgeHoverFrame) cancelAnimationFrame(edgeHoverFrame)
  })

  await loadCountries()
  loadSavedPolygonsLibrary()
  loadBookmarks()
  let restoredTabs = false
  if (refreshed || !cleanExit) {
    // A refresh or an unclean exit (task manager kill/crash) must not restore
    // a run that can no longer be controlled.
    try {
      localStorage.removeItem(POLYGONS_KEY)
      localStorage.removeItem(ORPHAN_LOCATIONS_KEY)
      localStorage.removeItem(TABS_STORE_KEY)
      localStorage.removeItem(ACTIVE_TAB_KEY)
    } catch {}
  } else {
    restoredTabs = loadTabsFromStorage()
    if (!restoredTabs) {
      // legacy migration: load old single-workspace state into first tab
      await loadSavedPolygons()
      loadOrphanMarkers()
      syncRefsToTab()
      persistTabs()
    } else {
      rebuildMapForActiveTab()
    }
  }

  function tabById(id: string | undefined) {
    return tabs.value.find(t => t.id === id)
  }

  unlisteners.push(await listen('generation:location', (event: any) => {
    const payload = event.payload
    const tab = tabById(payload.tabId)
    if (!tab) return
    if (tab.stopping) return
    const isActive = tab.id === activeTabId.value
    const tPolygons = isActive ? polygons.value : tab.polygons
    const tMarkers = isActive ? markers.value : tab.markers
    const tSeen = isActive ? seenMarkers : seenForTab(tMarkers)
    const polygon = tPolygons.find((p: Polygon) => p.id === payload.polygonId)
    if (!polygon) return
    const marker = payload.location as MarkerRecord
    const key = `${marker.panoId ?? ''}|${marker.source ?? ''}`
    if (tSeen.has(key)) return
    tSeen.add(key)
    marker.polygonId = payload.polygonId
    marker.areaName = polygon.name
    tMarkers.push(marker)
    polygon.found.push(marker)
    if (isActive) {
      if (markersVisible.value) addMarkerToMap(marker)
      setProgressStatus(`${polygon.name}: ${polygon.found.length}/${polygon.nbNeeded}`)
      persistTabs()
    } else {
      tab.status = `${polygon.name}: ${polygon.found.length}/${polygon.nbNeeded}`
      persistTabs()
    }
  }))
  unlisteners.push(await listen('generation:polygon-done', (event: any) => {
    const payload = event.payload
    const tab = tabById(payload.tabId)
    if (!tab) return
    const isActive = tab.id === activeTabId.value
    const tPolygons = isActive ? polygons.value : tab.polygons
    const polygon = tPolygons.find((p: Polygon) => p.id === payload.polygonId)
    const msg = polygon ? `${polygon.name} complete` : 'Polygon complete'
    if (isActive) { status.value = msg; persistTabs() }
    else { tab.status = msg; persistTabs() }
  }))
  unlisteners.push(await listen('generation:finished', (event: any) => {
    const payload = event.payload || {}
    const tab = tabById(payload.tabId)
    if (!tab) return
    const isActive = tab.id === activeTabId.value
    if (isActive) {
      if (!running.value) return
      stopElapsedTimer()
      running.value = false
      stopping.value = false
      status.value = `Finished · ${locationCount(markers.value.length)}`
      persistTabs()
    } else {
      if (!tab.running) return
      tab.running = false
      tab.stopping = false
      tab.status = `Finished · ${locationCount(tab.markers.length)}`
      persistTabs()
    }
  }))

  window.addEventListener('beforeunload', endSession)
  window.addEventListener('click', closeBookmarkMenu)
  window.addEventListener('keydown', onKeyDown)

  // Closing the app works like Reset: locations and selected countries are
  // dropped, settings are kept.
  try {
    const appWindow = getCurrentWindow()
    unlistenClose = await appWindow.onCloseRequested(async event => {
      event.preventDefault()
      try {
        for (const tab of tabs.value) {
          if (tab.running) {
            try { await invoke('stop_generation', { tabId: tab.id }) } catch {}
          }
        }
        syncRefsToTab()
        clearGenerationState()
        for (const tab of tabs.value) { tab.polygons = []; tab.markers = []; tab.orphanMarkers = []; tab.running = false; tab.stopping = false; tab.status = 'Ready'; tab.runElapsed = 0; tab.runStartedAt = 0 }
        // The window is about to be destroyed; a deferred write would never run.
        persistTabs(true)
        markCleanExit()
      } finally {
        await appWindow.destroy()
      }
    })
  } catch (error) {
    console.warn('close handler unavailable', error)
  }

  try {
    const update = await check()
    if (update) {
      updateAvailable.value = true
      updateVersion.value = update.version
      updateHandle = update
    }
  } catch (error) {
    console.warn('update check failed', error)
  }
})

onBeforeUnmount(() => {
  stopElapsedTimer()
  cancelClusterRebuild()
  window.removeEventListener('beforeunload', endSession)
  window.removeEventListener('click', closeBookmarkMenu)
  window.removeEventListener('keydown', onKeyDown)
  if (unlistenClose) unlistenClose()
  unlisteners.forEach(unlisten => unlisten())
  persistTabs(true)
  if (map) map.remove()
})

/**
 * Leaving the page (refresh, Ctrl+R) ends the session exactly like closing the
 * window: the backend run is stopped, locations and selected countries are
 * dropped, settings are kept.
 */
function endSession() {
  for (const tab of tabs.value) {
    if (tab.running) void invoke('stop_generation', { tabId: tab.id }).catch(() => {})
  }
  try {
    if (map) clearGenerationState()
    for (const tab of tabs.value) { tab.polygons = []; tab.markers = []; tab.orphanMarkers = []; tab.running = false; tab.stopping = false; tab.status = 'Ready'; tab.runElapsed = 0; tab.runStartedAt = 0 }
    syncRefsToTab()
    // The page is going away; a deferred write would never run.
    persistTabs(true)
    markCleanExit()
  } catch (error) {
    console.warn('clear on unload failed', error)
  }
  saveSettings(settings.value)
}

function markCleanExit() {
  try {
    localStorage.setItem(CLEAN_EXIT_KEY, '1')
  } catch {}
}

/** Locations from removed areas survive reloads even without their polygon. */
function loadOrphanMarkers() {
  try {
    const raw = localStorage.getItem(ORPHAN_LOCATIONS_KEY)
    if (!raw) return
    const saved = JSON.parse(raw)
    if (!Array.isArray(saved)) return
    for (const marker of saved) {
      const key = `${marker.panoId ?? ''}|${marker.source ?? ''}`
      if (seenMarkers.has(key)) continue
      seenMarkers.add(key)
      orphanMarkers.value.push(marker)
      markers.value.push(marker)
      addMarkerToMap(marker)
    }
  } catch (error) {
    console.warn('failed to load saved locations', error)
  }
}

async function loadSavedPolygons() {
  try {
    const raw = localStorage.getItem(POLYGONS_KEY)
    if (!raw) return
    const saved = JSON.parse(raw)
    if (!Array.isArray(saved)) return
    for (const polygon of saved) {
      polygons.value.push({
        id: polygon.id,
        name: polygon.name,
        geometry: polygon.geometry,
        nbNeeded: polygon.nbNeeded ?? 1000,
        found: [],
        countryCode: polygon.countryCode,
      })
      const record = polygons.value[polygons.value.length - 1]
      if (!polygon.id?.startsWith('country-')) addCustomLayer(polygon)
      for (const marker of polygon.found || []) {
        marker.polygonId = polygon.id
        marker.areaName = polygon.name
        seenMarkers.add(`${marker.panoId ?? ''}|${marker.source ?? ''}`)
        markers.value.push(marker)
        record.found.push(marker)
        addMarkerToMap(marker)
      }
    }
    refreshCountryStyles()
    if (markers.value.length) status.value = `${locationCount(markers.value.length)} loaded`
  } catch (error) {
    console.warn('failed to load saved polygons', error)
  }
}

function loadSavedPolygonsLibrary() {
  try {
    const raw = localStorage.getItem(SAVED_POLYGONS_KEY)
    if (!raw) return
    const saved = JSON.parse(raw)
    if (Array.isArray(saved)) savedPolygons.value = saved
  } catch (error) {
    console.warn('failed to load saved polygons library', error)
  }
}

function persistSavedPolygons() {
  try {
    localStorage.setItem(SAVED_POLYGONS_KEY, JSON.stringify(savedPolygons.value))
  } catch {}
}

function providerLabel(provider: string) {
  return providerNames[provider] || provider
}

function addCustomLayer(polygon: Polygon) {
  // `renderer` is a Path option that the GeoJSON typings do not list.
  const options = {
    pane: 'customPane',
    renderer: customRenderer,
    interactive: false,
    style: { color: '#e07a3f', weight: 2, fillOpacity: 0.1 },
  }
  customLayer.addLayer(L.geoJSON(polygon.geometry as any, options))
}

function roadmapLayer(name: string): L.Layer {
  switch (name) {
    case 'default':
      return L.tileLayer(GOOGLE_ROADMAP, { maxZoom: 20 })
    case 'night':
      return L.tileLayer(GOOGLE_ROADMAP_NIGHT, { maxZoom: 20 })
    case 'classic':
      return L.tileLayer(GOOGLE_ROADMAP_CLASSIC, { maxZoom: 20 })
    case 'retro':
      return L.tileLayer(GOOGLE_ROADMAP_RETRO, { maxZoom: 20 })
    case 'aubergine':
      return L.tileLayer(GOOGLE_ROADMAP_AUBERGINE, { maxZoom: 20 })
    case 'satellite':
      return L.tileLayer(GOOGLE_SATELLITE, { maxZoom: 20 })
    case 'terrain':
      return L.tileLayer(GOOGLE_TERRAIN, { maxZoom: 20 })
    case 'carto':
      return L.tileLayer('https://{s}.basemaps.cartocdn.com/dark_all/{z}/{x}/{y}@2x.png', { maxZoom: 20 })
    case 'osm':
      return L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', { maxZoom: 19 })
    default:
      return L.tileLayer(GOOGLE_ROADMAP_DARK, { maxZoom: 20 })
  }
}

function labelsLayer(name: string): L.Layer | null {
  switch (name) {
    case 'default':
      return L.tileLayer(GOOGLE_LABELS, { maxZoom: 20 })
    case 'night':
      return L.tileLayer(GOOGLE_LABELS_NIGHT, { maxZoom: 20 })
    case 'classic':
      return L.tileLayer(GOOGLE_LABELS_CLASSIC, { maxZoom: 20 })
    case 'retro':
      return L.tileLayer(GOOGLE_LABELS_RETRO, { maxZoom: 20 })
    case 'aubergine':
      return L.tileLayer(GOOGLE_LABELS_AUBERGINE, { maxZoom: 20 })
    case 'satellite':
      return L.tileLayer(GOOGLE_LABELS_SATELLITE, { maxZoom: 20 })
    case 'terrain':
      return L.tileLayer(GOOGLE_LABELS, { maxZoom: 20 })
    case 'carto':
    case 'osm':
      return null
    default:
      return L.tileLayer(GOOGLE_LABELS_DARK, { maxZoom: 20 })
  }
}

function setBase(name: string) {
  if (!map) return
  if (activeBase) map.removeLayer(activeBase)
  if (activeLabels) map.removeLayer(activeLabels)
  activeBase = roadmapLayer(name)
  activeLabels = labelsLayer(name)
  activeBase.addTo(map)
  if (coverageLayer) {
    // Re-add so the coverage overlay stays above the base tiles; the base
    // layer was just re-created and would otherwise cover it.
    map.removeLayer(coverageLayer)
    coverageLayer.addTo(map)
  }
  if (activeLabels) activeLabels.addTo(map)
  settings.value.mapTheme = name
}

function applyCoverage() {
  if (!map) return
  if (coverageLayer) {
    map.removeLayer(coverageLayer)
    coverageLayer = null
  }
  const coverage = settings.value.coverage
  if (!coverage.enabled) return
  const url = streetViewUrl({
    mode: coverage.mode,
    blobby: coverage.blobby,
    scheme: coverage.colorScheme,
  })
  coverageLayer = L.tileLayer(url, {
    maxZoom: 20,
    minZoom: 2,
    opacity: coverage.opacity,
  })
  coverageLayer.addTo(map)
  if (activeLabels) {
    map.removeLayer(activeLabels)
    activeLabels.addTo(map)
  }
}

function onProviderChange() {
  if (settings.value.provider === 'mapycz') {
    status.value = 'Mapy.cz provider needs an API key'
  }
}

function toggleMarkerLayer() {
  if (!map) return
  if (markersVisible.value) {
    buildMarkerLayers()
    if (settings.value.markers.cluster) {
      clusterLayer.addTo(map)
      rebuildClusters()
    } else {
      markerLayer.addTo(map)
    }
  } else {
    map.removeLayer(markerLayer)
    clusterLayer.clearLayers()
    // Free the layers instead of just hiding them: a six figure run would
    // otherwise keep every Leaflet marker alive while the pins are off.
    markerLayers.length = 0
    markerLayer.clearLayers()
    removeEmptyMarkerRenderer()
  }
  // Pano dots are independent of markers visibility
  if (map.getZoom() >= PANO_DOTS_ZOOM) {
    panoDotLayer.addTo(map)
    void refreshPanoDots()
  } else {
    map.removeLayer(panoDotLayer)
  }
}

async function loadCountries() {
  try {
    const response = await fetch('/geojson/world_borders.json')
    const data = await response.json()
    countryFeatures.value = data.features || []
    countryFeatures.value.forEach((feature, index) => {
      feature.properties = { ...(feature.properties || {}), __index: index }
    })
    countryLayer = L.geoJSON(data, {
      pane: 'countriesPane',
      style: featureStyle,
      onEachFeature: (feature, layer) => {
        const index = Number(feature.properties?.__index ?? -1)
        if (index >= 0) countryLayers.set(index, layer as L.GeoJSON)
        layer.on('click', (event: L.LeafletMouseEvent) => {
          if (running.value || drawing.value) return
          L.DomEvent.stopPropagation(event as any)
          if (index >= 0) toggleCountryByIndex(index)
        })
        layer.on('mouseover', () => {
          if (drawing.value) return
          const selected = polygons.value.some(p => p.id === countryId(feature))
          if (!selected) (layer as L.Path).setStyle({ opacity: 0.55, weight: 1, fillOpacity: 0.08 })
        })
        layer.on('mouseout', () => {
          if (drawing.value) return
          // Restore the shared style so a country selected while hovering keeps
          // its highlight.
          ;(layer as L.Path).setStyle(featureStyle(feature))
        })
      },
    }).addTo(map)
  } catch (error) {
    console.warn('failed to load countries', error)
  }
}

function countryId(feature: any) {
  return `country-${feature?.properties?.__index ?? feature?.properties?.code ?? ''}`
}

function featureStyle(feature: any) {
  const selected = polygons.value.some(p => p.id === countryId(feature))
  return {
    pane: 'countriesPane',
    color: selected ? '#e07a3f' : '#7d8794',
    weight: selected ? 1.5 : 1,
    // Unselected borders stay invisible; hovering reveals them.
    opacity: selected ? 0.9 : 0,
    fillColor: '#e07a3f',
    fillOpacity: selected ? 0.28 : 0,
  }
}

function refreshCountryStyles() {
  if (countryLayer) countryLayer.setStyle(featureStyle)
}

function pickCountry(index: number) {
  if (running.value) return
  countryQuery.value = ''
  searchOpen.value = false
  const id = `country-${index}`
  if (!polygons.value.some(p => p.id === id)) toggleCountryByIndex(index)
  const layer = countryLayers.get(index)
  if (layer) map.fitBounds((layer as any).getBounds(), { padding: [20, 20], maxZoom: 7 })
}

function toggleCountryByIndex(index: number) {
  if (running.value) return
  const feature = countryFeatures.value[index]
  if (!feature) return
  const id = `country-${index}`
  const existing = polygons.value.find(p => p.id === id)
  if (existing) {
    removePolygon(id)
  } else {
    polygons.value.push({
      id,
      name: feature.properties?.name || feature.properties?.code || `Country ${index}`,
      geometry: feature.geometry,
      nbNeeded: 1000,
      found: [],
      countryCode: feature.properties?.code,
    })
  }
  refreshCountryStyles()
  persistTabs()
}

function stopDrawPreviewFrame() {
  if (drawFrame) cancelAnimationFrame(drawFrame)
  drawFrame = 0
  pendingDrawPoint = null
}

function clearDrawPreview() {
  stopDrawPreviewFrame()
  if (!drawPreviewLine.value) return
  map.removeLayer(drawPreviewLine.value as any)
  drawPreviewLine.value = null
}

/** Shows the segment that would be added by the next click. */
function refreshDrawPreview() {
  const last = drawPoints.value[drawPoints.value.length - 1]
  if (!drawing.value || !last || !drawCursor) {
    clearDrawPreview()
    return
  }
  const latlngs = [last, drawCursor]
  if (drawPreviewLine.value) {
    drawPreviewLine.value.setLatLngs(latlngs)
  } else {
    drawPreviewLine.value = markRaw(L.polyline(latlngs, {
      pane: 'customPane', renderer: customRenderer, interactive: false,
      color: '#e07a3f', weight: 2, opacity: 0.6,
    }).addTo(map))
  }
}

function onDrawMouseMove(event: MouseEvent) {
  if (!drawing.value || !drawPoints.value.length) return
  const rect = map.getContainer().getBoundingClientRect()
  pendingDrawPoint = { x: event.clientX - rect.left, y: event.clientY - rect.top }
  if (drawFrame) return
  drawFrame = requestAnimationFrame(() => {
    drawFrame = 0
    if (!pendingDrawPoint || !drawing.value || !drawPoints.value.length) return
    drawCursor = markRaw(map.containerPointToLatLng(L.point(pendingDrawPoint.x, pendingDrawPoint.y)))
    refreshDrawPreview()
  })
}

function createDrawDot(latlng: L.LatLng, isFirst: boolean) {
  const dot = markRaw(L.circleMarker(latlng, {
    pane: 'drawPane', renderer: drawRenderer,
    interactive: isFirst,
    radius: isFirst ? 9 : 4,
    color: '#e07a3f', fillColor: isFirst ? '#ffffff' : '#e07a3f', fillOpacity: 1,
    weight: isFirst ? 2.5 : 1,
  }).addTo(map))
  if (isFirst) {
    dot.on('click', (e: any) => { L.DomEvent.stopPropagation(e); finishDraw() })
  }
  return dot
}

/** Adds a vertex to the in-progress polygon; a new point drops the redo history. */
function appendDrawPoint(latlng: L.LatLng, clearRedo = true) {
  const point = markRaw(latlng)
  const isFirst = drawPoints.value.length === 0
  // shallowRef needs a new array for template updates (e.g. the undo/redo buttons).
  drawPoints.value = [...drawPoints.value, point]
  if (clearRedo) redoDrawPoints.value = []
  drawMarkers.value = [...drawMarkers.value, createDrawDot(point, isFirst)]
  if (drawLine.value) {
    drawLine.value.setLatLngs([...drawPoints.value])
  } else {
    drawLine.value = markRaw(L.polyline([...drawPoints.value], {
      pane: 'customPane', renderer: customRenderer, interactive: false, color: '#e07a3f', weight: 2,
    }).addTo(map))
  }
  drawCursor = point
  refreshDrawPreview()
  status.value = `Drawing · ${drawPoints.value.length} vertices`
}

function onMapClick(event: L.LeafletMouseEvent) {
  if (running.value || editing.value) return
  if (!drawing.value) return
  // Finish by clicking near the first vertex.
  if (drawPoints.value.length >= 3) {
    const first = drawPoints.value[0]
    const a = map.latLngToContainerPoint(first)
    const b = map.latLngToContainerPoint(event.latlng)
    if (Math.hypot(a.x - b.x, a.y - b.y) <= 16) {
      finishDraw()
      return
    }
  }
  appendDrawPoint(event.latlng)
}

/** Removes the most recently placed vertex while drawing. */
function undoDrawPoint() {
  if (!drawing.value || !drawPoints.value.length) return
  const point = drawPoints.value[drawPoints.value.length - 1]
  const dot = drawMarkers.value[drawMarkers.value.length - 1]
  drawMarkers.value = drawMarkers.value.slice(0, -1)
  drawPoints.value = drawPoints.value.slice(0, -1)
  redoDrawPoints.value = [...redoDrawPoints.value, point]
  if (dot) map.removeLayer(dot as any)
  if (!drawPoints.value.length) {
    if (drawLine.value) {
      map.removeLayer(drawLine.value as any)
      drawLine.value = null
    }
  } else if (drawLine.value) {
    drawLine.value.setLatLngs([...drawPoints.value])
  }
  refreshDrawPreview()
  status.value = drawPoints.value.length
    ? `Drawing · ${drawPoints.value.length} vertices`
    : 'Click to place vertices · click first point or double-click to finish · Backspace / Ctrl+Z to undo'
}

/** Restores the most recently undone vertex. */
function redoDrawPoint() {
  if (!drawing.value || !redoDrawPoints.value.length) return
  const point = redoDrawPoints.value[redoDrawPoints.value.length - 1]
  redoDrawPoints.value = redoDrawPoints.value.slice(0, -1)
  appendDrawPoint(point, false)
}

function toggleDraw() {
  if (running.value) return
  if (drawing.value) finishDraw()
  else if (editing.value) finishEdit()
  else {
    drawing.value = true
    drawPoints.value = []
    redoDrawPoints.value = []
    drawCursor = null
    clearDrawPreview()
    map.doubleClickZoom.disable()
    map.getContainer().classList.add('is-drawing')
    map.getContainer().style.cursor = 'crosshair'
    status.value = 'Click to place vertices · click first point or double-click to finish · Backspace / Ctrl+Z to undo'
  }
}

function onDblClick() {
  if (drawing.value) finishDraw()
  else if (editing.value) finishEdit()
}
function finishDraw() {
  if (running.value || !drawing.value) return
  if (drawPoints.value.length >= 3) {
    const coordinates = drawPoints.value.map(point => [point.lng, point.lat])
    coordinates.push(coordinates[0])
    const geometry = { type: 'Polygon', coordinates: [coordinates] }
    const polygon: Polygon = {
      id: `poly-${Date.now()}`,
      name: `Custom polygon ${polygons.value.filter(p => p.id.startsWith('poly-')).length + 1}`,
      geometry,
      nbNeeded: 1000,
      found: [],
    }
    polygons.value.push(polygon)
    addCustomLayer(polygon)
    persistTabs()
  }
  cancelDrawing()
  status.value = 'Ready'
}

/** Drops the in-progress draw overlays and leaves draw mode. */
function cancelDrawing() {
  drawMarkers.value.forEach(dot => map.removeLayer(dot as any))
  drawMarkers.value = []
  if (drawLine.value) {
    map.removeLayer(drawLine.value as any)
    drawLine.value = null
  }
  drawPoints.value = []
  redoDrawPoints.value = []
  drawCursor = null
  clearDrawPreview()
  if (drawing.value) {
    drawing.value = false
    map.doubleClickZoom.enable()
    map.getContainer().classList.remove('is-drawing')
    map.getContainer().style.cursor = ''
  }
  removeEmptyMarkerRenderer()
}

function askClearPolygonLocations(polygon: Polygon) {
  if (running.value || !polygon.found.length) return
  polygonToClear.value = polygon
  clearPolyOpen.value = true
}

function cancelClearPolygonLocations() {
  clearPolyOpen.value = false
  polygonToClear.value = null
}

function confirmClearPolygonLocations() {
  if (running.value) return
  const polygon = polygonToClear.value
  cancelClearPolygonLocations()
  if (!polygon) return
  removeMarkerRecords(polygon.found)
  polygon.found = []
  persistTabs(true)
  status.value = `Cleared locations in "${polygon.name}"`
}

/** Keeps a polygon's locations on the map once the polygon itself is gone. */
function transferPolygonMarkers(polygon: Polygon) {
  for (const found of polygon.found) {
    const marker = found as MarkerRecord
    // Detach from the removed area so a later area with the same id cannot
    // claim these locations; keep the name for export grouping.
    delete marker.polygonId
    marker.areaName = polygon.name
    orphanMarkers.value.push(marker)
  }
  polygon.found = []
}

function restoreCustomLayers() {
  customLayer.clearLayers()
  polygons.value.filter(p => !p.id.startsWith('country-')).forEach(addCustomLayer)
}

function renamePolygon(polygon: Polygon) {
  if (running.value) return
  renameSessionPolygon.value = polygon
  renameSavedPolygonTarget.value = null
  renameName.value = polygon.name
  renameError.value = ''
  renameOpen.value = true
}

function renameSavedPolygon(saved: any) {
  if (running.value) return
  renameSessionPolygon.value = null
  renameSavedPolygonTarget.value = saved
  renameName.value = saved.name
  renameError.value = ''
  renameOpen.value = true
}

function cancelRename() {
  renameOpen.value = false
  renameSessionPolygon.value = null
  renameSavedPolygonTarget.value = null
  renameName.value = ''
  renameError.value = ''
}

function confirmRename() {
  if (running.value) return
  const name = renameName.value.trim()
  if (renameSavedPolygonTarget.value && name) {
    const duplicate = savedPolygons.value.some(item =>
      item !== renameSavedPolygonTarget.value && String(item.name).toLowerCase() === name.toLowerCase())
    if (duplicate) {
      renameError.value = `A saved polygon named "${name}" already exists`
      return
    }
  }
  if (renameSessionPolygon.value) {
    if (name) renameSessionPolygon.value.name = name
    persistTabs()
  } else if (renameSavedPolygonTarget.value) {
    if (name) renameSavedPolygonTarget.value.name = name
    persistSavedPolygons()
  }
  const finalName = name || renameSessionPolygon.value?.name || renameSavedPolygonTarget.value?.name || ''
  status.value = `Renamed to "${finalName}"`
  cancelRename()
}

function removePolygon(id: string) {
  if (running.value) return
  if (editing.value?.id === id) cancelEdit()
  const polygon = polygons.value.find(p => p.id === id)
  if (polygon) transferPolygonMarkers(polygon)
  polygons.value = polygons.value.filter(p => p.id !== id)
  if (!id.startsWith('country-')) restoreCustomLayers()
  refreshCountryStyles()
  persistTabs()
  if (polygon) status.value = `Removed "${polygon.name}" · locations kept`
}

function askSavePolygon(polygon: Polygon) {
  if (running.value) return
  polygonToSave.value = polygon
  saveName.value = polygon.name
  saveError.value = ''
  savePolyOpen.value = true
}

function cancelSavePolygon() {
  savePolyOpen.value = false
  polygonToSave.value = null
  saveName.value = ''
  saveError.value = ''
}

function confirmSavePolygon() {
  if (!polygonToSave.value) return
  const name = saveName.value.trim() || polygonToSave.value.name
  if (savedPolygons.value.some(item => String(item.name).toLowerCase() === name.toLowerCase())) {
    saveError.value = `A saved polygon named "${name}" already exists`
    return
  }
  savedPolygons.value.push({
    id: `saved-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    name,
    geometry: polygonToSave.value.geometry,
    nbNeeded: polygonToSave.value.nbNeeded ?? 1000,
  })
  persistSavedPolygons()
  cancelSavePolygon()
  status.value = `Saved "${name}"`
}

function loadSavedPolygon(saved: any) {
  if (running.value) return
  const polygon: Polygon = {
    id: `area-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
    name: saved.name,
    geometry: saved.geometry,
    nbNeeded: saved.nbNeeded ?? 1000,
    found: [],
  }
  polygons.value.push(polygon)
  addCustomLayer(polygon)
  refreshCountryStyles()
  persistTabs()
  status.value = `Loaded "${saved.name}"`
}


function askDeleteSavedPolygon(saved: any) {
  if (running.value) return
  savedPolygonToDelete.value = saved
  deleteSavedOpen.value = true
}

function cancelDeleteSavedPolygon() {
  deleteSavedOpen.value = false
  savedPolygonToDelete.value = null
}

function confirmDeleteSavedPolygon() {
  if (running.value) return
  const id = savedPolygonToDelete.value?.id
  cancelDeleteSavedPolygon()
  if (id) {
    savedPolygons.value = savedPolygons.value.filter(item => item.id !== id)
    persistSavedPolygons()
    status.value = 'Saved polygon deleted'
  }
}

function removeAllPolygons() {
  if (running.value) return
  polygons.value.forEach(transferPolygonMarkers)
  polygons.value = []
  customLayer.clearLayers()
  refreshCountryStyles()
  persistTabs()
  status.value = 'Areas removed · locations kept'
}

async function importGeoJson() {
  if (running.value) return
  try {
    const selected = await openDialog({ filters: [{ name: 'GeoJSON', extensions: ['json', 'geojson'] }] })
    if (!selected || Array.isArray(selected)) return
    const text = await invoke<string>('read_text_file', { path: selected })
    const data = JSON.parse(text)
    const features = data.type === 'FeatureCollection' ? data.features : [data]
    for (const feature of features) {
      const geometry = feature.geometry || feature
      if (!geometry || !geometry.type) continue
      const polygon: Polygon = {
        id: `poly-${Date.now()}-${Math.random().toString(36).slice(2, 6)}`,
        name: feature.properties?.name || `Imported ${polygons.value.length + 1}`,
        geometry,
        nbNeeded: 1000,
        found: [],
      }
      polygons.value.push(polygon)
      addCustomLayer(polygon)
    }
    status.value = `Imported ${features.length} polygon(s)`
    persistTabs()
  } catch (error) {
    status.value = `Import failed: ${String(error)}`
  }
}

function onGoalChange(polygon: Polygon) {
  if (!Number.isFinite(polygon.nbNeeded) || polygon.nbNeeded < 0) polygon.nbNeeded = 0
  polygon.nbNeeded = Math.max(polygon.found.length, polygon.nbNeeded)
  persistTabs()
  // A running generator reads this goal on its next loop, so the change takes
  // effect immediately. Once the run has finished, the user starts a new one.
  if (running.value && !stopping.value) {
    invoke('update_goals', {
      tabId: activeTabId.value,
      goals: [{ id: polygon.id, nbNeeded: polygon.nbNeeded }],
    }).catch(error => console.warn('goal update failed', error))
  }
}

function markerColour(marker: Marker) {
  switch (marker.markerType) {
    case 'gen1': return '#24ac20'
    case 'gen2or3': return '#9a28ca'
    case 'gen4': return '#2880ca'
    case 'newRoad': return '#ca283f'
    case 'noBlueLine': return '#e412d2'
    default: return '#e07a3f'
  }
}

function markerVisible(marker: Marker) {
  switch (marker.markerType) {
    case 'gen1': return settings.value.markers.gen1
    case 'gen2or3': return settings.value.markers.gen2Or3
    case 'gen4': return settings.value.markers.gen4
    case 'newRoad': return settings.value.markers.newRoad
    case 'noBlueLine': return settings.value.markers.noBlueLine
    default: return true
  }
}

function ensureMarkerRenderer() {
  if (map && !map.hasLayer(markerRenderer)) markerRenderer.addTo(map)
}

/** An empty canvas renderer still covers the map and swallows country clicks. */
function removeEmptyMarkerRenderer() {
  if (drawing.value || editing.value || drawMarkers.value.length) return
  if (markerLayer.getLayers().length === 0 && map.hasLayer(markerRenderer)) {
    map.removeLayer(markerRenderer)
    // Leaflet cancels the pending canvas frame when the renderer leaves the map
    // but keeps its request id, so later redraw requests are skipped and a fresh
    // canvas stays blank until the next zoom. Drop the id so markers added right
    // after (tab switch, cluster toggle) are painted immediately.
    ;(markerRenderer as any)._redrawRequest = null
  }
}

function clusterCellKey(lat: number, lng: number, zoom: number) {
  const point = map.project([lat, lng], zoom)
  return `${Math.floor(point.x / CLUSTER_PIXEL_SIZE)}:${Math.floor(point.y / CLUSTER_PIXEL_SIZE)}`
}

/** Pixel-grid clustering: counts split naturally as the zoom level changes. */
function rebuildClusters() {
  if (!map || !clusterLayer) return
  clusterLayer.clearLayers()
  if (!settings.value.markers.cluster || !markersVisible.value || drawing.value || editing.value) return
  // Drawing/editing temporarily reattaches the shared canvas renderer. In
  // cluster mode it is empty, so remove it or it covers the cluster icons.
  removeEmptyMarkerRenderer()

  const zoom = map.getZoom()
  const cells = new Map<string, MarkerRecord[]>()
  for (const { marker } of markerLayers) {
    if (!markerVisible(marker)) continue
    const key = clusterCellKey(marker.lat, marker.lng, zoom)
    const bucket = cells.get(key)
    if (bucket) bucket.push(marker)
    else cells.set(key, [marker])
  }

  for (const bucket of cells.values()) {
    if (bucket.length === 1) {
      const marker = bucket[0]
      const pin = L.marker([marker.lat, marker.lng], {
        pane: 'clusterPane',
        icon: L.divIcon({
          className: 'pin-cluster pin-cluster--single',
          html: `<span style="--pin:${markerColour(marker)}"></span>`,
          iconSize: [12, 12],
          iconAnchor: [6, 6],
        }),
      })
      pin.on('click', (event: any) => {
        L.DomEvent.stopPropagation(event)
        openPanorama(marker)
      })
      clusterLayer.addLayer(pin)
      continue
    }

    const group = bucket
    const centerPoint = group.reduce(
      (sum, marker) => sum.add(map.project([marker.lat, marker.lng], zoom)),
      L.point(0, 0),
    ).divideBy(group.length)
    const cluster = L.marker(map.unproject(centerPoint, zoom), {
      pane: 'clusterPane',
      icon: L.divIcon({
        className: 'pin-cluster',
        html: `<span>${group.length}</span>`,
        iconSize: [36, 36],
        iconAnchor: [18, 18],
      }),
    })
    cluster.on('click', (event: any) => {
      L.DomEvent.stopPropagation(event)
      if (drawing.value || editing.value) return
      if (map.getZoom() >= map.getMaxZoom()) {
        status.value = `${group.length} locations at this zoom`
        return
      }
      const bounds = L.latLngBounds(group.map(marker => L.latLng(marker.lat, marker.lng)))
      map.fitBounds(bounds, {
        padding: [60, 60],
        maxZoom: Math.min(map.getZoom() + CLUSTER_ZOOM_STEP, map.getMaxZoom()),
      })
    })
    clusterLayer.addLayer(cluster)
  }
}

function scheduleClusterRebuild() {
  if (!map || !settings.value.markers.cluster) return
  clusterDirty = true
  if (clusterTimer) return
  // A rebuild projects every marker, so a long run would spend a growing share
  // of the main thread redrawing cluster counts that nobody can read at that
  // rate. Big lists get a slower refresh, which is still live enough to watch.
  const delay = markerLayers.length > 20000 ? 500 : 120
  clusterTimer = window.setTimeout(() => {
    clusterTimer = undefined
    if (!clusterDirty) return
    clusterDirty = false
    rebuildClusters()
  }, delay)
}

function cancelClusterRebuild() {
  if (clusterTimer) window.clearTimeout(clusterTimer)
  clusterTimer = undefined
  clusterDirty = false
}

function addMarkerToMap(marker: MarkerRecord) {
  const colour = markerColour(marker)
  const layer = L.circleMarker([marker.lat, marker.lng], {
    pane: 'markersPane',
    renderer: markerRenderer,
    radius: 5,
    color: '#0d0f11',
    weight: 1,
    fillColor: colour,
    fillOpacity: 1,
  })
  layer.on('click', () => openPanorama(marker))
  markerLayers.push({ marker, layer })
  if (settings.value.markers.cluster) scheduleClusterRebuild()
  else if (markerVisible(marker)) layer.addTo(markerLayer)
}

/**
 * Pins hidden: locations are still recorded for export, but no Leaflet layer is
 * allocated for them. Long runs reach six figures, and the layers are rebuilt
 * in one pass when the pins are switched back on.
 */
function buildMarkerLayers() {
  if (!markersVisible.value || markerLayers.length) return
  for (const marker of markers.value) addMarkerToMap(marker)
}

function removeMarkerRecord(marker: MarkerRecord) {
  // `marker` can be a reactive proxy (from `polygon.found`) while
  // `markerLayers` holds the raw objects, so compare against the raw value.
  const raw = toRaw(marker)
  const index = markers.value.indexOf(raw as MarkerRecord)
  if (index >= 0) markers.value.splice(index, 1)
  const entryIndex = markerLayers.findIndex(entry => toRaw(entry.marker) === raw)
  if (entryIndex >= 0) {
    markerLayer.removeLayer(markerLayers[entryIndex].layer)
    markerLayers.splice(entryIndex, 1)
    removeEmptyMarkerRenderer()
    if (settings.value.markers.cluster) scheduleClusterRebuild()
  }
}

/** Bulk removal keeps large clears linear instead of searching per marker. */
function removeMarkerRecords(list: MarkerRecord[]) {
  if (!list.length) return
  const raws = new Set(list.map(marker => toRaw(marker)))
  markers.value = markers.value.filter(marker => !raws.has(toRaw(marker)))

  let kept = 0
  for (let i = 0; i < markerLayers.length; i++) {
    const entry = markerLayers[i]
    if (raws.has(toRaw(entry.marker))) {
      markerLayer.removeLayer(entry.layer)
    } else {
      markerLayers[kept++] = entry
    }
  }
  markerLayers.length = kept

  removeEmptyMarkerRenderer()
  if (settings.value.markers.cluster) scheduleClusterRebuild()
}

function refreshMarkerVisibility() {
  buildMarkerLayers()
  if (settings.value.markers.cluster) {
    scheduleClusterRebuild()
  } else {
    ensureMarkerRenderer()
    markerLayers.forEach(({ marker, layer }) => {
      if (markerVisible(marker)) layer.addTo(markerLayer)
      else markerLayer.removeLayer(layer)
    })
    removeEmptyMarkerRenderer()
  }
  saveSettings(settings.value)
}

function panoTileKey(tile: { x: number; y: number }) {
  return `${tile.x},${tile.y}`
}

/** Re-inserting on write keeps `panoDotTiles` in least-recently-added order. */
function setPanoDotTile(key: string, dots: PanoDotTile['dots']) {
  if (panoDotTiles.has(key)) panoDotTiles.delete(key)
  panoDotTiles.set(key, dots)
  while (panoDotTiles.size > PANO_DOT_TILE_LIMIT) {
    const oldest = panoDotTiles.keys().next()
    if (oldest.done) break
    panoDotTiles.delete(oldest.value)
  }
}

function panoTileFor(lat: number, lng: number) {
  const scale = 2 ** PANO_DOT_TILE_ZOOM
  const clampedLat = Math.max(-85.05112878, Math.min(85.05112878, lat))
  const sin = Math.sin((clampedLat * Math.PI) / 180)
  const x = Math.floor(((lng + 180) / 360) * scale)
  const y = Math.floor((0.5 - Math.log((1 + sin) / (1 - sin)) / (4 * Math.PI)) * scale)
  return {
    x: ((x % scale) + scale) % scale,
    y: Math.max(0, Math.min(scale - 1, y)),
  }
}

function visiblePanoTiles() {
  const scale = 2 ** PANO_DOT_TILE_ZOOM
  const bounds = map.getBounds()
  let west = Math.floor(((bounds.getWest() + 180) / 360) * scale)
  let east = Math.floor(((bounds.getEast() + 180) / 360) * scale)
  if (east < west) east += scale
  const north = panoTileFor(bounds.getNorth(), 0).y
  const south = panoTileFor(bounds.getSouth(), 0).y
  const tiles: Array<{ x: number; y: number }> = []
  for (let x = west; x <= east; x++) {
    for (let y = north; y <= south; y++) {
      tiles.push({ x: ((x % scale) + scale) % scale, y })
    }
  }
  return tiles
}

function drawPanoDots() {
  if (!map || !panoDotLayer) return
  panoDotLayer.clearLayers()
  if (map.getZoom() < PANO_DOTS_ZOOM) return
  for (const tile of visiblePanoTiles()) {
    for (const dot of panoDotTiles.get(panoTileKey(tile)) || []) {
      panoDotLayer.addLayer(L.circleMarker([dot.lat, dot.lng], {
        pane: 'panoPointsPane',
        renderer: panoRenderer,
        radius: 2.5,
        color: '#ff0000',
        weight: 0,
        fillColor: '#ff0000',
        fillOpacity: 0.7,
        interactive: false,
      }))
    }
  }
}

function refreshPanoDots() {
  if (!map || !panoDotLayer) return
  if (map.getZoom() < PANO_DOTS_ZOOM) {
    panoDotLayer.clearLayers()
    return
  }
  const tiles = visiblePanoTiles()
  const pending = tiles.filter(tile => {
    const key = panoTileKey(tile)
    return !panoDotTiles.has(key) && !panoDotFetching.has(key)
  })
  if (pending.length) {
    pending.forEach(tile => panoDotFetching.add(panoTileKey(tile)))
    void invoke<PanoDotTile[]>('fetch_pano_dots', {
      tiles: pending.map(tile => [tile.x, tile.y]),
    }).then(result => {
      for (const tile of result) setPanoDotTile(panoTileKey(tile), tile.dots)
      pending.forEach(tile => {
        const key = panoTileKey(tile)
        panoDotFetching.delete(key)
        if (!panoDotTiles.has(key)) setPanoDotTile(key, [])
      })
      drawPanoDots()
    }).catch(error => {
      console.warn('pano dots failed', error)
      pending.forEach(tile => {
        const key = panoTileKey(tile)
        panoDotFetching.delete(key)
        if (!panoDotTiles.has(key)) setPanoDotTile(key, [])
      })
      drawPanoDots()
    })
  }
  drawPanoDots()
}

function openPanorama(marker: Marker) {
  const provider = (marker.source || '').replace('_pano', '').replace('qq', 'tencent')
  const heading = marker.heading ?? 0
  const pitch = marker.pitch ?? 0
  const zoom = marker.zoom ?? 0
  let url = ''
  switch (provider) {
    case 'google':
      url = `https://www.google.com/maps/@?api=1&map_action=pano&pano=${marker.panoId}&heading=${heading}&pitch=${pitch}&fov=${180 / 2 ** zoom}`
      break
    case 'yandex':
      url = `https://yandex.com/maps/?l=stv%2Csta&ll=${marker.lng},${marker.lat}&panorama%5Bdirection%5D=${heading},0&panorama%5Bfull%5D=true&panorama%5Bid%5D=${marker.panoId}&panorama%5Bpoint%5D=${marker.lng},${marker.lat}`
      break
    case 'tencent':
      url = `https://qq-map.netlify.app/#base=roadmap&zoom=18&center=${marker.lat},${marker.lng}&pano=${marker.panoId}&heading=${heading}&pitch=${pitch}&svz=0`
      break
    case 'baidu':
      url = `https://map.baidu.com/?newmap=1&shareurl=1&panotype=street&l=21&tn=B_NORMAL_MAP&sc=0&panoid=${marker.panoId}&heading=${heading}&pitch=${pitch}&pid=${marker.panoId}`
      break
    case 'apple':
      url = `https://lookmap.skzk.dev/#c=18/${marker.lat}/${marker.lng}&p=${marker.lat}/${marker.lng}&a=${heading}/${pitch}`
      break
    case 'bing':
      url = `https://www.bing.com/maps/?cc=cn&style=x&lvl=18&id=${marker.panoId}&cp=${marker.lat}%7E${marker.lng}&dir=${heading}&pi=${pitch}&setlang=en`
      break
    case 'kakao':
      url = `https://map.kakao.com/?map_type=TYPE_MAP&map_attribute=ROADVIEW&panoid=${marker.panoId}&pan=${heading}&tilt=${pitch}`
      break
    case 'naver':
      url = `https://map.naver.com/p?c=10.00,0,0,0,adh&p=${marker.panoId},${heading > 180 ? heading - 360 : heading},${pitch},80`
      break
    case 'mapycz':
      url = `https://mapy.cz/app?pid=${marker.panoId}&yaw=${heading}&pitch=${pitch}&x=${marker.lng}&y=${marker.lat}&z=15`
      break
    case 'mapillary':
      url = `https://www.mapillary.com/app/?lat=${marker.lat}&lng=${marker.lng}&z=15&pKey=${marker.panoId}&focus=photo&x=${heading}&y=${pitch}&zoom=${zoom}`
      break
    case 'openmap':
      url = `https://vn-map.netlify.app/#zoom=15&center=${marker.lat},${marker.lng}&pano=${marker.panoId}&ppos=${marker.lat},${marker.lng}&heading=${heading}&pitch=${pitch}`
      break
    case 'asig':
      url = `https://360.asig.gov.al/AlbaniaStreetView/player2/?sv_startup_pano=${marker.panoId}&sv_startup_heading=${heading}&sv_startup_tilt=&sv_startup_zoom=${zoom}&map_center=${marker.lat},${marker.lng}&map_zoom=15&v_lat=${marker.lat}&v_lng=${marker.lng}&vl_showshare=yes`
      break
    case 'vegbilder':
      url = `https://vegbilder.atlas.vegvesen.no/?lat=${marker.lat}&lng=${marker.lng}&zoom=15&view=image&imageId=${marker.panoId}&year=${marker.imageDate?.slice(0, 4) || ''}`
      break
    default:
      url = `https://www.google.com/maps/@?api=1&map_action=pano&pano=${marker.panoId}&heading=${heading}&pitch=${pitch}&fov=${180 / 2 ** zoom}`
  }
  openUrl(url).catch(error => { status.value = `Could not open Street View: ${String(error)}` })
}

function startElapsedTimer() {
  runElapsed.value = 0
  runStartedAt = performance.now()
  if (elapsedTimer) window.clearInterval(elapsedTimer)
  elapsedTimer = window.setInterval(() => {
    runElapsed.value = (performance.now() - runStartedAt) / 1000
  }, 100)
}

function stopElapsedTimer() {
  if (!elapsedTimer) return
  runElapsed.value = (performance.now() - runStartedAt) / 1000
  window.clearInterval(elapsedTimer)
  elapsedTimer = undefined
}

function formatElapsed(seconds: number) {
  const whole = Math.floor(seconds)
  if (whole < 60) return `${seconds.toFixed(1)}s`
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, '0')}`
}

function toggleRun() {
  if (running.value) stop()
  else start()
}

async function start() {
  if (!polygons.value.length) {
    status.value = 'Select at least one country or draw a polygon'
    return
  }
  if (!polygons.value.some(p => p.found.length < p.nbNeeded)) {
    status.value = 'All location goals are already met'
    return
  }
  // Area and drawing tools are locked once the run starts.
  if (drawing.value) cancelDrawing()
  if (editing.value) cancelEdit()
  runElapsed.value = 0
  running.value = true
  stopping.value = false
  status.value = 'Starting…'
  const polygonInput = polygons.value.map(p => ({
    id: p.id,
    name: p.name,
    geometry: p.geometry,
    nbNeeded: p.nbNeeded,
    found: p.found,
  }))
  try {
    await invoke('start_generation', {
      tabId: activeTabId.value,
      settings: settings.value,
      polygons: polygonInput,
    })
    startElapsedTimer()
    persistTabs()
  } catch (error) {
    running.value = false
    status.value = `Start failed: ${String(error)}`
  }
}

async function stop(tabId = activeTabId.value) {
  const tab = tabs.value.find(t => t.id === tabId)
  if (tabId === activeTabId.value) stopping.value = true
  else if (tab) tab.stopping = true
  try {
    await invoke('stop_generation', { tabId })
  } catch (error) {
    console.warn('stop failed', error)
  }
  if (tabId === activeTabId.value) {
    stopElapsedTimer()
    running.value = false
    stopping.value = false
    status.value = 'Stopped'
  } else if (tab) {
    tab.running = false
    tab.stopping = false
    tab.status = 'Stopped'
  }
  persistTabs()
}

const confirmOpen = ref(false)
const clearAllOpen = ref(false)
const clearPolyOpen = ref(false)
const polygonToClear = ref<Polygon | null>(null)
const polygonExportOpen = ref(false)
const polygonExportSelection = ref<string[]>([])
const polygonExportSeparate = ref(false)
const exportingPolygons = ref(false)
const savedPolygons = ref<any[]>([])
const savedPolygonQuery = ref('')
const savePolyOpen = ref(false)
const polygonToSave = ref<Polygon | null>(null)
const saveName = ref('')
const saveError = ref('')
const renameOpen = ref(false)
const renameName = ref('')
const renameSessionPolygon = ref<Polygon | null>(null)
const renameSavedPolygonTarget = ref<any>(null)
const renameError = ref('')
const deleteSavedOpen = ref(false)
const savedPolygonToDelete = ref<any>(null)
const exportNotice = ref('')
const copying = ref(false)
let exportNoticeTimer: number | undefined

const filteredSavedPolygons = computed(() => {
  const query = savedPolygonQuery.value.trim().toLowerCase()
  if (!query) return savedPolygons.value
  return savedPolygons.value.filter(item => String(item.name || '').toLowerCase().includes(query))
})

/** "1 location" / "24 locations". */
function locationCount(count: number) {
  return `${count} ${count === 1 ? 'location' : 'locations'}`
}

/** Flag image URL (falls back to the ISO code if it cannot load). */
function flagUrl(code: string) {
  return `https://flagcdn.com/16x12/${code.toLowerCase()}.png`
}

function onFlagError(event: Event) {
  const img = event.target as HTMLImageElement
  if (img) {
    img.style.display = 'none'
    const code = img.nextElementSibling as HTMLElement | null
    if (code) code.style.display = 'inline'
  }
}

/** Short-lived confirmation shown under the export buttons. */
function showExportNotice(text: string) {
  exportNotice.value = text
  if (exportNoticeTimer) window.clearTimeout(exportNoticeTimer)
  exportNoticeTimer = window.setTimeout(() => {
    exportNotice.value = ''
  }, 2600)
}

let lastProgressAt = 0

/** Progress events can arrive faster than the UI needs to repaint. */
function setProgressStatus(text: string) {
  const now = Date.now()
  if (now - lastProgressAt < 120) return
  lastProgressAt = now
  status.value = text
}

async function resetGeneration() {
  if (!markers.value.length) return
  if (running.value) await stop()
  confirmOpen.value = true
}

async function confirmReset() {
  confirmOpen.value = false
  clearAllLocations()
  status.value = 'Generation reset'
}

/** Clears countries, locations and drawings but keeps the settings. */
function clearGenerationState() {
  stopElapsedTimer()
  runElapsed.value = 0
  seenMarkers.clear()
  cancelDrawing()
  if (editing.value) cancelEdit()
  markers.value = []
  orphanMarkers.value = []
  markerLayers.length = 0
  markerLayer.clearLayers()
  cancelClusterRebuild()
  clusterLayer.clearLayers()
  removeEmptyMarkerRenderer()
  panoDotLayer.clearLayers()
  markersVisible.value = true
  markerLayer.addTo(map)
  panoDotLayer.addTo(map)
  polygons.value = []
  customLayer.clearLayers()
  refreshCountryStyles()
  // Write immediately: the app can be closing right after this.
  persistTabs(true)
}

function cancelReset() {
  confirmOpen.value = false
}

function vertexIcon(active: boolean): L.DivIcon {
  return L.divIcon({
    className: active ? 'edit-vertex' : 'edit-vertex edit-vertex--edge',
    html: '', iconSize: [12, 12], iconAnchor: [6, 6],
  })
}

function makeEditHandle(pt: L.LatLng): EditHandle {
  const handle: EditHandle = {
    marker: markRaw(L.marker(pt, {
      icon: vertexIcon(true), draggable: true, pane: 'markersPane',
    } as any).addTo(map)),
    latlng: markRaw(pt),
  }
  handle.marker.on('drag', () => {
    handle.latlng = markRaw(handle.marker.getLatLng())
    const idx = editHandles.value.indexOf(handle)
    if (idx < 0) return
    const points = [...editPoints.value]
    points[idx] = handle.latlng
    editPoints.value = points
    if (editLine.value) editLine.value.setLatLngs([...editPoints.value])
  })
  handle.marker.on('dblclick', (e: any) => {
    L.DomEvent.stopPropagation(e)
    const idx = editHandles.value.indexOf(handle)
    if (idx >= 0) removeEditVertex(idx)
  })
  return handle
}

function insertEditVertex(index: number, latlng: L.LatLng): EditHandle {
  const handle = makeEditHandle(latlng)
  const handles = [...editHandles.value]
  handles.splice(index, 0, handle)
  editHandles.value = handles
  const points = [...editPoints.value]
  points.splice(index, 0, markRaw(latlng))
  editPoints.value = points
  if (editLine.value) editLine.value.setLatLngs([...editPoints.value])
  return handle
}

function hideEdgeHandle() {
  if (edgeHandle.value && map.hasLayer(edgeHandle.value)) {
    map.removeLayer(edgeHandle.value as any)
  }
  edgeInsertIndex = -1
  edgeLatlng = null
}

function moveAddedHandle(latlng: L.LatLng) {
  if (!edgeAddedHandle) return
  edgeAddedHandle.latlng = markRaw(latlng)
  edgeAddedHandle.marker.setLatLng(edgeAddedHandle.latlng)
  const idx = editHandles.value.indexOf(edgeAddedHandle)
  if (idx < 0) return
  const points = [...editPoints.value]
  points[idx] = edgeAddedHandle.latlng
  editPoints.value = points
  if (editLine.value) editLine.value.setLatLngs([...editPoints.value])
}

function ensureEdgeHandle(): L.Marker {
  if (edgeHandle.value) return edgeHandle.value
  const marker = markRaw(L.marker([0, 0], {
    icon: vertexIcon(false), draggable: true, pane: 'markersPane', zIndexOffset: 1000,
  } as any))
  marker.on('click', (e: any) => {
    L.DomEvent.stopPropagation(e)
    if (edgeInsertIndex < 0 || !edgeLatlng) return
    insertEditVertex(edgeInsertIndex + 1, edgeLatlng)
    hideEdgeHandle()
  })
  marker.on('dragstart', () => {
    edgeDragging = true
    if (edgeInsertIndex < 0 || !edgeLatlng) return
    edgeAddedHandle = insertEditVertex(edgeInsertIndex + 1, edgeLatlng)
  })
  marker.on('drag', () => moveAddedHandle(marker.getLatLng()))
  marker.on('dragend', () => {
    moveAddedHandle(marker.getLatLng())
    edgeDragging = false
    edgeAddedHandle = null
    hideEdgeHandle()
  })
  edgeHandle.value = marker
  return marker
}

/** Finds the polygon edge under the cursor and the exact point on it. */
function nearestEdge(point: L.Point): { index: number; latlng: L.LatLng } | null {
  let best: { index: number; latlng: L.LatLng } | null = null
  let bestDistance = Infinity
  const points = editPoints.value
  for (let i = 0; i < points.length; i++) {
    const a = map.latLngToContainerPoint(points[i])
    const b = map.latLngToContainerPoint(points[(i + 1) % points.length])
    const dx = b.x - a.x
    const dy = b.y - a.y
    const lengthSq = dx * dx + dy * dy
    const t = lengthSq
      ? Math.max(0, Math.min(1, ((point.x - a.x) * dx + (point.y - a.y) * dy) / lengthSq))
      : 0
    const px = a.x + t * dx
    const py = a.y + t * dy
    // Existing corners have their own handles; don't stack the add handle there.
    if (Math.min(Math.hypot(point.x - a.x, point.y - a.y), Math.hypot(point.x - b.x, point.y - b.y)) < 8) continue
    const distance = Math.hypot(point.x - px, point.y - py)
    if (distance < bestDistance) {
      bestDistance = distance
      best = { index: i, latlng: markRaw(map.containerPointToLatLng(L.point(px, py))) }
    }
  }
  return bestDistance <= 14 ? best : null
}

function refreshEdgeHandle(point: L.Point) {
  if (edgeDragging) return
  const near = nearestEdge(point)
  if (!near) {
    hideEdgeHandle()
    return
  }
  edgeInsertIndex = near.index
  edgeLatlng = near.latlng
  const marker = ensureEdgeHandle()
  marker.setLatLng(near.latlng)
  if (!map.hasLayer(marker)) marker.addTo(map)
}

function cancelEdgeHover() {
  if (edgeHoverFrame) cancelAnimationFrame(edgeHoverFrame)
  edgeHoverFrame = 0
  pendingEdgePoint = null
}

function onEditMouseMove(event: MouseEvent) {
  if (!editing.value) return
  const rect = map.getContainer().getBoundingClientRect()
  pendingEdgePoint = { x: event.clientX - rect.left, y: event.clientY - rect.top }
  if (edgeHoverFrame) return
  edgeHoverFrame = requestAnimationFrame(() => {
    edgeHoverFrame = 0
    if (!pendingEdgePoint || !editing.value) return
    refreshEdgeHandle(L.point(pendingEdgePoint.x, pendingEdgePoint.y))
  })
}

function startEdit(polygon: Polygon) {
  if (running.value) return
  if (drawing.value) finishDraw()
  if (editing.value) finishEdit()
  editing.value = polygon
  const coords = (polygon.geometry as any).coordinates[0] as number[][]
  editPoints.value = coords.slice(0, -1).map(c => markRaw(L.latLng(c[1], c[0])))
  cancelEdgeHover()
  hideEdgeHandle()
  editHandles.value.forEach(h => map.removeLayer(h.marker as any))
  editHandles.value = editPoints.value.map(pt => makeEditHandle(pt))
  // Hide the original polygon layer while editing; other custom polygons stay.
  customLayer.clearLayers()
  polygons.value.filter(p => p.id !== polygon.id && !p.id.startsWith('country-')).forEach(addCustomLayer)
  editLine.value = markRaw(L.polygon([...editPoints.value], {
    pane: 'customPane', renderer: customRenderer, interactive: false,
    color: '#e07a3f', weight: 2, fillOpacity: 0.1,
  }).addTo(map))
  map.doubleClickZoom.disable()
  map.getContainer().style.cursor = 'grab'
  status.value = 'Drag vertices to reshape · hover an edge, then click or drag to add a point · double-click a vertex to remove · Enter/Esc to finish'
}

function removeEditVertex(idx: number) {
  if (editPoints.value.length <= 3) return
  const handle = editHandles.value[idx]
  if (handle) map.removeLayer(handle.marker as any)
  editHandles.value = editHandles.value.filter((_, i) => i !== idx)
  editPoints.value = editPoints.value.filter((_, i) => i !== idx)
  hideEdgeHandle()
  if (editLine.value) editLine.value.setLatLngs([...editPoints.value])
}

function finishEdit() {
  if (!editing.value) return
  if (editPoints.value.length < 3) {
    status.value = 'A polygon needs at least three vertices'
    return
  }
  const polygon = editing.value
  const coordinates = editPoints.value.map(p => [p.lng, p.lat])
  coordinates.push(coordinates[0])
  polygon.geometry = { type: 'Polygon', coordinates: [coordinates] }
  cancelEdit(false)
  restoreCustomLayers()
  persistTabs()
  status.value = 'Polygon updated'
}

function cancelEdit(restore = true) {
  cancelEdgeHover()
  hideEdgeHandle()
  edgeDragging = false
  edgeAddedHandle = null
  editHandles.value.forEach(h => map.removeLayer(h.marker as any))
  editHandles.value = []
  if (editLine.value) { map.removeLayer(editLine.value as any); editLine.value = null }
  editPoints.value = []
  editing.value = null
  map.doubleClickZoom.enable()
  map.getContainer().style.cursor = ''
  removeEmptyMarkerRenderer()
  if (restore) restoreCustomLayers()
  status.value = 'Editing cancelled'
}
function askClearAllLocations() {
  if (running.value || !markers.value.length) return
  clearAllOpen.value = true
}

function clearAllLocations() {
  seenMarkers.clear()
  polygons.value.forEach(polygon => { polygon.found = [] })
  markers.value = []
  orphanMarkers.value = []
  markerLayers.length = 0
  markerLayer.clearLayers()
  cancelClusterRebuild()
  clusterLayer.clearLayers()
  removeEmptyMarkerRenderer()
  persistTabs(true)
}

function confirmClearAllLocations() {
  if (running.value) return
  clearAllOpen.value = false
  clearAllLocations()
  status.value = 'All locations cleared'
}

function exportPanoId(marker: Marker) {
  if (settings.value.panoId === 'disable') return null
  if (settings.value.panoId === 'prefix') {
    const label = marker.source?.includes('qq')
      ? 'TENCENT'
      : (marker.source || '').replace('_pano', '').toUpperCase()
    return `${label}:${marker.panoId}`
  }
  return marker.panoId
}

function buildExport(markerList: MarkerRecord[]) {
  return markerList.map(marker => ({
    panoId: exportPanoId(marker),
    lat: marker.lat,
    lng: marker.lng,
    heading: marker.heading,
    pitch: marker.pitch,
    zoom: marker.zoom,
    country: marker.country,
    region: marker.region,
    locality: marker.locality,
    road: marker.road,
    imageDate: marker.imageDate,
    source: marker.source,
    updateType: marker.updateType,
    links: marker.links?.slice(0, 4) || [],
    extra: { tags: settings.value.tag ? marker.extra?.tags || [] : [] },
  }))
}

async function copyMarkers(markerList: MarkerRecord[]) {
  if (copying.value) return
  copying.value = true
  // Let the spinner paint before the (possibly heavy) serialisation blocks.
  await new Promise<void>(resolve => requestAnimationFrame(() => resolve()))
  try {
    const text = JSON.stringify(buildExport(markerList))
    try {
      await navigator.clipboard.writeText(text)
    } catch {
      const area = document.createElement('textarea')
      area.value = text
      document.body.appendChild(area)
      area.select()
      document.execCommand('copy')
      document.body.removeChild(area)
    }
    showExportNotice(`Copied ${locationCount(markerList.length)}`)
  } catch {
    showExportNotice('Could not copy to the clipboard')
  } finally {
    copying.value = false
  }
}

// Computed from polygons only (O(polygons)), so pushing thousands of markers
// does not rebuild the name on every location event.
const exportFileName = computed(() => {
  const countries = [...new Set(polygons.value.map(polygon => (polygon.name || '').trim()).filter(Boolean))]
  const label = countries.length === 0
    ? 'All-countries'
    : countries.length === 1
      ? countries[0]
      : `${countries.length}-countries`
  return `${safeName(label)}-${markers.value.length}-locations`
})

function exportJson(markerList: MarkerRecord[]) {
  const name = `${exportBaseName(markerList)}.json`
  saveText(name, JSON.stringify(buildExport(markerList), null, 2), 'json')
}

function exportCsv(markerList: MarkerRecord[]) {
  const header = 'panoId,lat,lng,heading,pitch,zoom,imageDate,updateType,country,region,locality,road,source'
  const rows = buildExport(markerList).map(item => [
    item.panoId ?? '',
    item.lat,
    item.lng,
    item.heading,
    item.pitch,
    item.zoom,
    item.imageDate ?? '',
    item.updateType ?? '',
    item.country ?? '',
    item.region ?? '',
    item.locality ?? '',
    item.road ?? '',
    item.source ?? '',
  ].map(value => `"${String(value).replaceAll('"', '""')}"`).join(','))
  const name = `${exportBaseName(markerList)}.csv`
  saveText(name, [header, ...rows].join('\n'), 'csv')
}

/** GeoJSON FeatureCollection, matching the website's polygon/layer export. */
function polygonExportData(list: Polygon[]) {
  return {
    type: 'FeatureCollection',
    features: list.map(polygon => ({
      type: 'Feature',
      properties: {
        name: polygon.name,
        ...(polygon.countryCode ? { countryCode: polygon.countryCode } : {}),
      },
      geometry: polygon.geometry,
    })),
  }
}

/** One polygon saves directly; multiple polygons get a small export panel. */
function exportPolygons() {
  const list = customPolygons.value
  if (!list.length) {
    showExportNotice('No drawn polygons to export')
    return
  }
  if (list.length === 1) {
    void savePolygonFiles([list[0]], false)
    return
  }
  polygonExportSelection.value = list.map(polygon => polygon.id)
  polygonExportSeparate.value = false
  polygonExportOpen.value = true
}

function cancelPolygonExport() {
  polygonExportOpen.value = false
}

async function confirmPolygonExport() {
  if (exportingPolygons.value) return
  const list = customPolygons.value.filter(polygon => polygonExportSelection.value.includes(polygon.id))
  if (!list.length) return
  const separate = polygonExportSeparate.value
  cancelPolygonExport()
  await savePolygonFiles(list, separate)
}

function uniquePolygonExportFiles(list: Polygon[]) {
  const used = new Set<string>()
  return list.map(polygon => {
    const base = safeName(polygon.name)
    let name = `${base}.json`
    let suffix = 2
    while (used.has(name.toLowerCase())) {
      name = `${base}-${suffix++}.json`
    }
    used.add(name.toLowerCase())
    return { name, content: JSON.stringify(polygonExportData([polygon]), null, 2) }
  })
}

async function savePolygonFiles(list: Polygon[], separate: boolean) {
  exportingPolygons.value = true
  try {
    if (!separate) {
      const name = list.length === 1
        ? `${safeName(list[0].name)}.json`
        : 'drawn-polygons.json'
      await saveText(name, JSON.stringify(polygonExportData(list), null, 2), 'json')
      return
    }

    const files = uniquePolygonExportFiles(list)
    let folder: string
    try {
      const selected = await openDialog({
        directory: true,
        multiple: false,
        title: 'Choose folder for polygon exports',
      })
      if (typeof selected !== 'string') {
        showExportNotice('Folder selection cancelled')
        return
      }
      folder = selected
    } catch (error) {
      console.warn('folder picker failed, downloading polygon files instead', error)
      files.forEach(file => downloadText(file.name, file.content, false))
      showExportNotice(`Downloaded ${files.length} polygon files`)
      return
    }

    const subfolder = 'drawn-polygons'
    const target = await joinPath(folder, subfolder)
    let saved = 0
    for (const file of files) {
      const path = await joinPath(target, file.name)
      await invoke('write_text_file', { path, content: file.content })
      saved++
    }
    showExportNotice(`Saved ${saved} polygon ${saved === 1 ? 'file' : 'files'} in ${subfolder}`)
  } finally {
    exportingPolygons.value = false
  }
}

/** "Estonia-1000-locations" (or "3-countries-1000-locations" for mixed exports). */
function exportBaseName(markerList: MarkerRecord[]) {
  const polygonNames = new Map(polygons.value.map(polygon => [polygon.id, polygon.name]))
  const countries = [...new Set(markerList
    .map(marker => ((marker.polygonId && polygonNames.get(marker.polygonId)) || marker.areaName || marker.country || '').trim())
    .filter(Boolean))]
  const label = countries.length === 0
    ? 'All-countries'
    : countries.length === 1
      ? countries[0]
      : `${countries.length}-countries`
  return `${safeName(label)}-${markerList.length}-locations`
}

function safeName(name: string) {
  return name
    .replace(/[<>:"/\\|?*\u0000-\u001f]+/g, '-')
    .replace(/\s+/g, ' ')
    .replace(/^[\s.-]+|[\s.-]+$/g, '') || 'map-generator'
}

async function saveText(name: string, content: string, extension: string) {
  try {
    const path = await saveDialog({
      defaultPath: name,
      filters: [{ name: extension.toUpperCase(), extensions: [extension] }],
    })
    if (!path) {
      showExportNotice('Save cancelled')
      return
    }
    await invoke('write_text_file', { path, content })
    showExportNotice(`Saved ${name}`)
    return
  } catch (error) {
    console.warn('native save failed, falling back to download', error)
  }
  downloadText(name, content)
}

function downloadText(name: string, content: string, notify = true) {
  const blob = new Blob([content], { type: 'text/plain' })
  const url = URL.createObjectURL(blob)
  const anchor = document.createElement('a')
  anchor.href = url
  anchor.download = name
  anchor.click()
  URL.revokeObjectURL(url)
  if (notify) showExportNotice(`Downloaded ${name}`)
}

function isGenerationChecked(key: string) {
  return !!settings.value.findByGeneration?.[generationProviderKey.value]?.[key]
}

function setGenerationChecked(key: string, event: Event) {
  const checked = (event.target as HTMLInputElement).checked
  if (!settings.value.findByGeneration) settings.value.findByGeneration = {}
  if (!settings.value.findByGeneration[generationProviderKey.value]) {
    settings.value.findByGeneration[generationProviderKey.value] = {}
  }
  settings.value.findByGeneration[generationProviderKey.value][key] = checked
}

function onKeyDown(event: KeyboardEvent) {
  const target = event.target as HTMLElement
  const tag = target?.tagName?.toLowerCase()
  if (tag === 'input' || tag === 'select' || tag === 'textarea') return
  if (event.code === 'Space') {
    event.preventDefault()
    toggleRun()
  }
  if (event.code === 'Escape') {
    if (drawing.value) {
      cancelDrawing()
      status.value = 'Drawing cancelled'
    } else if (editing.value) {
      cancelEdit()
    }
  }
  if (event.code === 'Enter' && editing.value) {
    event.preventDefault()
    finishEdit()
  }
  if (drawing.value && (event.ctrlKey || event.metaKey) && event.code === 'KeyZ') {
    event.preventDefault()
    if (event.shiftKey) redoDrawPoint()
    else undoDrawPoint()
    return
  }
  if (drawing.value && (event.ctrlKey || event.metaKey) && event.code === 'KeyY') {
    event.preventDefault()
    redoDrawPoint()
    return
  }
  if (drawing.value && (event.code === 'Backspace' || event.code === 'Delete')) {
    event.preventDefault()
    undoDrawPoint()
  }
}

async function onNotificationToggle() {
  const notification = settings.value.notification
  if (!notification.enabled || notification.target === 'discord') return
  try {
    const granted = await notificationGranted()
    if (!granted) await requestNotificationPermission()
  } catch (error) {
    console.warn('notification permission failed', error)
  }
}

async function installUpdate() {
  if (!updateHandle) return
  updating.value = true
  updateProgress.value = 0
  updateError.value = ''
  status.value = 'Downloading update…'
  let total = 0
  let downloaded = 0
  try {
    await updateHandle.downloadAndInstall((event: any) => {
      if (event.event === 'Started') {
        total = event.data?.contentLength ?? 0
        updateProgress.value = 0
      } else if (event.event === 'Progress') {
        downloaded += event.data?.chunkLength ?? 0
        if (total > 0) {
          updateProgress.value = Math.min(100, Math.round((downloaded / total) * 100))
        }
      } else if (event.event === 'Finished') {
        updateProgress.value = 100
      }
    })
    status.value = 'Update installed, restarting…'
    await relaunch()
  } catch (error: any) {
    console.error('update install failed', error)
    updateError.value = String(error?.message || error)
    status.value = 'Update failed: ' + updateError.value
  } finally {
    updating.value = false
  }
}
</script>
