(function () {
  const THEMES = ['tokyo', 'github-dark', 'catppuccin', 'light'];

  const XTERM_THEMES = {
    tokyo: {
      background: '#131622',
      foreground: '#d8dee9',
      cursor: '#7aa2f7',
      selectionBackground: 'rgba(122, 162, 247, 0.28)',
      black: '#15161e',
      red: '#f7768e',
      green: '#9ece6a',
      yellow: '#e0af68',
      blue: '#7aa2f7',
      magenta: '#bb9af7',
      cyan: '#7dcfff',
      white: '#a9b1d6',
      brightBlack: '#414868',
      brightRed: '#f7768e',
      brightGreen: '#9ece6a',
      brightYellow: '#e0af68',
      brightBlue: '#7aa2f7',
      brightMagenta: '#bb9af7',
      brightCyan: '#7dcfff',
      brightWhite: '#c0caf5'
    },
    'github-dark': {
      background: '#12171e',
      foreground: '#e6edf3',
      cursor: '#58a6ff',
      selectionBackground: 'rgba(88, 166, 255, 0.28)',
      black: '#0d1117',
      red: '#ff7b72',
      green: '#3fb950',
      yellow: '#d29922',
      blue: '#58a6ff',
      magenta: '#bc8cff',
      cyan: '#39c5cf',
      white: '#b1bac4',
      brightBlack: '#6e7681',
      brightRed: '#ffa198',
      brightGreen: '#56d364',
      brightYellow: '#e3b341',
      brightBlue: '#79c0ff',
      brightMagenta: '#d2a8ff',
      brightCyan: '#56d4dd',
      brightWhite: '#ffffff'
    },
    catppuccin: {
      background: '#141420',
      foreground: '#cdd6f4',
      cursor: '#cba6f7',
      selectionBackground: 'rgba(203, 166, 247, 0.28)',
      black: '#45475a',
      red: '#f38ba8',
      green: '#a6e3a1',
      yellow: '#f9e2af',
      blue: '#89b4fa',
      magenta: '#f5c2e7',
      cyan: '#94e2d5',
      white: '#bac2de',
      brightBlack: '#585b70',
      brightRed: '#f38ba8',
      brightGreen: '#a6e3a1',
      brightYellow: '#f9e2af',
      brightBlue: '#89b4fa',
      brightMagenta: '#f5c2e7',
      brightCyan: '#94e2d5',
      brightWhite: '#a6adc8'
    },
    light: {
      background: '#f4f6f9',
      foreground: '#1e293b',
      cursor: '#2563eb',
      selectionBackground: 'rgba(37, 99, 235, 0.2)',
      black: '#0f172a',
      red: '#dc2626',
      green: '#15803d',
      yellow: '#b45309',
      blue: '#1d4ed8',
      magenta: '#7e22ce',
      cyan: '#0e7490',
      white: '#e2e8f0',
      brightBlack: '#64748b',
      brightRed: '#ef4444',
      brightGreen: '#16a34a',
      brightYellow: '#d97706',
      brightBlue: '#2563eb',
      brightMagenta: '#9333ea',
      brightCyan: '#0891b2',
      brightWhite: '#0f172a'
    }
  };

  const workspaceEl = document.querySelector('.mdv-workspace');
  const sidebarFilesEl = document.querySelector('.mdv-sidebar-files');
  const mdZoneEl = document.getElementById('mdv-md-zone');
  const termTabBarEl = document.getElementById('mdv-term-tabbar');
  const termTabsEl = document.getElementById('mdv-term-tabs');
  const termTabAddBtn = document.getElementById('mdv-term-tab-add');
  const btnTermNewTabMenu = document.getElementById('mdv-term-new-tab-menu-btn');
  const termNewTabKbdEl = document.getElementById('mdv-term-new-tab-kbd');
  const termZoneEl = document.getElementById('mdv-term-zone');
  const sideZoneEl = document.getElementById('mdv-side-zone');
  const zoneResizerEl = document.getElementById('mdv-zone-resizer');
  const initialHtmlHolder = document.getElementById('mdv-initial-html');
  const tocListEl = document.getElementById('mdv-toc-list');
  const fileListEl = document.getElementById('mdv-file-list');
  const fileNameEl = document.getElementById('mdv-filename');
  const liveDotEl = document.getElementById('mdv-live-dot');
  const reloadPillEl = document.getElementById('mdv-reload-pill');
  const termFontSelect = document.getElementById('mdv-term-font-select');
  const tabNamingSelect = document.getElementById('mdv-tab-naming-select');
  const themeSelect = document.getElementById('mdv-theme-select');
  const wslSettingsRowEl = document.getElementById('mdv-wsl-settings-row');
  const wslSelect = document.getElementById('mdv-wsl-select');
  const btnFiles = document.getElementById('mdv-toggle-files');
  const btnMdRefresh = document.getElementById('mdv-md-refresh');
  const btnTreeRefresh = document.getElementById('mdv-tree-refresh');
  const btnToc = document.getElementById('mdv-toggle-toc');
  const btnWide = document.getElementById('mdv-toggle-wide');
  const btnSplitV = document.getElementById('mdv-split-vertical');
  const btnSplitH = document.getElementById('mdv-split-horizontal');
  const btnFocusTermZone = document.getElementById('mdv-focus-term-zone');
  const btnToggleSideZone = document.getElementById('mdv-toggle-side-zone');
  const btnTermV = document.getElementById('mdv-term-vertical');
  const btnTermH = document.getElementById('mdv-term-horizontal');
  const uiScaleSelect = document.getElementById('mdv-ui-scale-select');
  const fontPtSelect = document.getElementById('mdv-font-pt-select');
  const btnToggleMusicWidget = document.getElementById('mdv-toggle-music-widget');
  const musicTogglePillEl = document.getElementById('mdv-music-toggle-pill');
  const btnToggleMiniBrowser = document.getElementById('mdv-toggle-mini-browser');
  const miniBrowserPillEl = document.getElementById('mdv-mini-browser-pill');
  const btnSearch = document.getElementById('mdv-open-search');
  const btnErrorLogs = document.getElementById('mdv-open-error-logs');
  const errorLogsPillEl = document.getElementById('mdv-error-logs-pill');
  const btnHelp = document.getElementById('mdv-open-help');
  const btnCheckUpdates = document.getElementById('mdv-check-updates');
  const checkUpdatesLabelEl = document.getElementById('mdv-check-updates-label');
  const appVersionPillEl = document.getElementById('mdv-app-version-pill');
  const settingsUpdateDotEl = document.getElementById('mdv-settings-update-dot');
  const settingsWrapEl = document.getElementById('mdv-settings-wrap');
  const btnSettings = document.getElementById('mdv-settings-btn');
  const settingsPopoverEl = document.getElementById('mdv-settings-popover');
  const homeWrapEl = document.getElementById('mdv-home-wrap');
  const btnHome = document.getElementById('mdv-home-btn');
  const homeCloudIconEl = document.getElementById('mdv-home-cloud-icon');
  const homePopoverEl = document.getElementById('mdv-home-popover');
  const termWslWrapEl = document.getElementById('mdv-term-wsl-wrap');
  const btnTermWsl = document.getElementById('mdv-term-wsl-btn');
  const termWslLabelEl = document.getElementById('mdv-term-wsl-label');
  const termWslPopoverEl = document.getElementById('mdv-term-wsl-popover');
  const termIbxWrapEl = document.getElementById('mdv-term-ibx-wrap');
  const btnTermInstabox = document.getElementById('mdv-term-instabox-btn');
  const termIbxPopoverEl = document.getElementById('mdv-term-ibx-popover');
  const termMoreWrapEl = document.getElementById('mdv-term-more-wrap');
  const btnTermMore = document.getElementById('mdv-term-more-btn');
  const termMorePopoverEl = document.getElementById('mdv-term-more-popover');
  const btnTermZoomMenu = document.getElementById('mdv-term-zoom-menu-btn');
  const termZoomMenuLabelEl = document.getElementById('mdv-term-zoom-menu-label');
  const bgActivityBtnEl = document.getElementById('mdv-bg-activity-btn');
  const topbarEl = document.getElementById('mdv-topbar');
  const workspaceCrumbEl = document.querySelector('.mdv-workspace-crumb-main');
  const explorerWorkspaceTitleEl = document.querySelector('.mdv-explorer-header .mdv-panel-title');
  const btnWinMin = document.getElementById('mdv-win-min');
  const btnWinMax = document.getElementById('mdv-win-max');
  const btnWinClose = document.getElementById('mdv-win-close');

  const isNativeWinHost = Boolean(
    window.__MDV_NATIVE_WIN__ ||
    window.chrome?.webview ||
    new URLSearchParams(location.search).get('native_win') === '1'
  );
  const isNativeMacHost = Boolean(
    window.__MDV_NATIVE_MAC__ ||
    new URLSearchParams(location.search).get('native_mac') === '1'
  );
  const isWindowsPlatform = Boolean(
    isNativeWinHost || /Win/i.test(navigator.platform || navigator.userAgent || '')
  );
  let lastWindowFocusAt = 0;
  let lastWindowBlurAt = 0;

  function postNativeWin(msg) {
    if (!isNativeWinHost && !isNativeMacHost) return;
    if (window.ipc?.postMessage) {
      window.ipc.postMessage(msg);
    } else if (window.chrome?.webview?.postMessage) {
      window.chrome.webview.postMessage(msg);
    }
  }

  let knownErrorLogCount = 0;
  function updateErrorLogsBadgeUi(nextCount) {
    const n = Math.max(0, Number(nextCount) || 0);
    knownErrorLogCount = n;
    if (!errorLogsPillEl) return;
    if (n > 0) {
      errorLogsPillEl.textContent = n > 99 ? '99+' : String(n);
      errorLogsPillEl.classList.add('is-has-errors');
    } else {
      errorLogsPillEl.textContent = 'Logs';
      errorLogsPillEl.classList.remove('is-has-errors');
    }
  }

  const clientErrDedupMap = new Map();
  let clientErrBurstWindowStart = 0;
  let clientErrBurstCount = 0;

  function collectClientErrorDiagnostics() {
    const diag = {
      dpr: window.devicePixelRatio || 1,
      visibility: document.visibilityState || 'unknown',
      host: isNativeWinHost ? 'native-win' : isNativeMacHost ? 'native-mac' : 'browser'
    };
    try {
      const mem = window.performance?.memory;
      if (mem && typeof mem.usedJSHeapSize === 'number') {
        diag.jsHeapMB = {
          used: Math.round(mem.usedJSHeapSize / 1048576),
          total: Math.round((mem.totalJSHeapSize || 0) / 1048576),
          limit: Math.round((mem.jsHeapSizeLimit || 0) / 1048576)
        };
      }
    } catch {}
    try {
      if (typeof termPanes !== 'undefined' && termPanes instanceof Map) {
        diag.totalTermPanes = termPanes.size;
        let vis = 0;
        for (const p of termPanes.values()) {
          if (typeof isPaneEffectivelyHidden === 'function' && !isPaneEffectivelyHidden(p)) {
            vis++;
          }
        }
        diag.visibleTermPanes = vis;
      }
      if (typeof workspaceTabs !== 'undefined' && Array.isArray(workspaceTabs)) {
        diag.workspaceTabs = workspaceTabs.length;
      }
      const mbEl = document.getElementById('mdv-mini-browser');
      if (mbEl) {
        diag.miniBrowserOpen = !mbEl.hidden;
      }
    } catch {}
    return diag;
  }

  function logClientError(category, message, details = {}, level = 'ERROR') {
    try {
      const now = Date.now();
      if (now - clientErrBurstWindowStart > 30000) {
        clientErrBurstWindowStart = now;
        clientErrBurstCount = 0;
      }
      if (clientErrBurstCount >= 25) return;

      const cleanCat = String(category || 'FRONTEND_ERROR').trim() || 'FRONTEND_ERROR';
      const cleanMsg = String(message || 'Unknown frontend error').trim() || 'Unknown frontend error';
      const dedupKey = `${cleanCat}|${cleanMsg.slice(0, 180)}`;
      const prevAt = clientErrDedupMap.get(dedupKey) || 0;
      if (now - prevAt < 5000) return;
      if (clientErrDedupMap.size > 80) {
        for (const [k, ts] of clientErrDedupMap.entries()) {
          if (now - ts > 30000) clientErrDedupMap.delete(k);
        }
      }
      clientErrDedupMap.set(dedupKey, now);
      clientErrBurstCount++;

      const eventId = `fe-${now.toString(36)}-${Math.random().toString(36).slice(2, 8)}`;
      const payload = {
        eventId,
        level: String(level || 'ERROR').toUpperCase(),
        category: cleanCat,
        source: isNativeWinHost ? 'frontend-win' : isNativeMacHost ? 'frontend-mac' : 'frontend',
        message: cleanMsg,
        details: {
          ...(details && typeof details === 'object' ? details : { value: String(details) }),
          diag: collectClientErrorDiagnostics()
        }
      };
      const rawJson = JSON.stringify(payload);
      if (isNativeWinHost || isNativeMacHost) {
        postNativeWin(`errlog:${rawJson}`);
      }
      if (typeof fetch === 'function') {
        fetch('/api/error-log', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: rawJson,
          keepalive: true
        }).catch(() => {});
      }
      updateErrorLogsBadgeUi(knownErrorLogCount + 1);
    } catch {}
  }

  window.__mdvLogClientError = logClientError;

  window.addEventListener(
    'error',
    (ev) => {
      try {
        const target = ev?.target;
        if (target && target !== window && (target.tagName || target.src || target.href)) {
          const tag = String(target.tagName || 'ELEMENT').toUpperCase();
          const url = String(target.src || target.href || '').slice(0, 300);
          if (!url || url === 'about:blank') return;
          logClientError(
            'ASSET_LOAD_ERROR',
            `Failed to load <${tag.toLowerCase()}> resource: ${url}`,
            { tag, url },
            'WARN'
          );
          return;
        }
        const err = ev?.error;
        const msg = String(ev?.message || err?.message || 'Uncaught JS error');
        if (msg.includes('ResizeObserver loop')) return;
        logClientError('JS_UNCAUGHT_ERROR', msg, {
          filename: ev?.filename || '',
          lineno: ev?.lineno || 0,
          colno: ev?.colno || 0,
          stack: err?.stack ? String(err.stack).slice(0, 4000) : ''
        });
      } catch {}
    },
    true
  );

  window.addEventListener('unhandledrejection', (ev) => {
    try {
      const reason = ev?.reason;
      if (reason?.name === 'AbortError') return;
      const msg =
        typeof reason === 'string'
          ? reason
          : String(reason?.message || reason || 'Unhandled Promise rejection');
      logClientError('JS_UNHANDLED_REJECTION', msg, {
        name: reason?.name || '',
        stack: reason?.stack ? String(reason.stack).slice(0, 4000) : ''
      });
    } catch {}
  });

  if (isNativeWinHost) {
    window.__MDV_NATIVE_WIN__ = true;
    document.documentElement.classList.add('is-native-win');
    if (typeof window.__MDV_WIN_MAXIMIZED__ === 'boolean') {
      document.documentElement.setAttribute(
        'data-win-maximized',
        window.__MDV_WIN_MAXIMIZED__ ? 'true' : 'false'
      );
    }
    btnWinMin?.addEventListener('click', () => postNativeWin('minimize'));
    btnWinMax?.addEventListener('click', () => postNativeWin('toggle_maximize'));
    btnWinClose?.addEventListener('click', () => {
      if (typeof window.__mdvFlushBeforeNativeClose === 'function') {
        window.__mdvFlushBeforeNativeClose();
      } else {
        postNativeWin('close');
      }
    });

    const isInteractiveTopbarTarget = (target) =>
      Boolean(
        target?.closest?.(
          'button, select, input, a, .mdv-combobox, .mdv-combobox-popover, .mdv-settings-wrap, .mdv-settings-popover, .mdv-home-wrap, .mdv-home-popover, .mdv-term-wsl-wrap, .mdv-wsl-popover, .mdv-term-ibx-wrap, .mdv-ibx-popover, .mdv-term-more-wrap, .mdv-term-more-popover, .mdv-btn-pill-group, .mdv-win-controls'
        )
      );

    topbarEl?.addEventListener('dblclick', (e) => {
      if (e.button !== 0 || isInteractiveTopbarTarget(e.target)) return;
      e.preventDefault();
      postNativeWin('toggle_maximize');
    });

    topbarEl?.addEventListener('mousedown', (e) => {
      if (e.button !== 0 || e.detail > 1 || isInteractiveTopbarTarget(e.target)) return;
      const startX = e.screenX;
      const startY = e.screenY;
      let dragged = false;
      const onMove = (mv) => {
        if (dragged) return;
        if (Math.abs(mv.screenX - startX) >= 3 || Math.abs(mv.screenY - startY) >= 3) {
          dragged = true;
          cleanup();
          postNativeWin('drag');
        }
      };
      const cleanup = () => {
        window.removeEventListener('mousemove', onMove, true);
        window.removeEventListener('mouseup', cleanup, true);
      };
      window.addEventListener('mousemove', onMove, true);
      window.addEventListener('mouseup', cleanup, true);
    });

    document.querySelector('.mdv-win-resize-ring')?.addEventListener('mousedown', (e) => {
      if (e.button !== 0) return;
      const edge = e.target.closest('[data-win-resize]')?.getAttribute('data-win-resize');
      if (edge) {
        e.preventDefault();
        postNativeWin(`resize:${edge}`);
      }
    });
  }
  const totalFilesEl = document.getElementById('mdv-total-files');
  const fileFilterEl = document.getElementById('mdv-file-filter');
  const expandTreeBtn = document.getElementById('mdv-tree-expand-all');
  const collapseTreeBtn = document.getElementById('mdv-tree-collapse-all');
  const modalEl = document.getElementById('mdv-modal');
  const modalBodyEl = document.getElementById('mdv-modal-body');

  // Side Panel Tabs & Toolbars
  const tabMarkdownPanelEl = document.getElementById('mdv-tab-markdown');
  const tabClickupPanelEl = document.getElementById('mdv-tab-clickup');
  const tabCalendarPanelEl = document.getElementById('mdv-tab-calendar');
  const tabMailPanelEl = document.getElementById('mdv-tab-mail');
  const tabGithubPanelEl = document.getElementById('mdv-tab-github');
  const mdToolbarEl = document.getElementById('mdv-md-toolbar');
  const cuToolbarEl = document.getElementById('mdv-cu-toolbar');
  const gcalToolbarEl = document.getElementById('mdv-gcal-toolbar');
  const gmailToolbarEl = document.getElementById('mdv-gmail-toolbar');
  const ghToolbarEl = document.getElementById('mdv-gh-toolbar');

  // Google Calendar & Gmail elements
  const gcalCountChipEl = document.getElementById('mdv-gcal-count-chip');
  const gcalRefreshBtn = document.getElementById('mdv-gcal-refresh');
  const gcalSettingsBtn = document.getElementById('mdv-gcal-settings-btn');
  const gcalAuthViewEl = document.getElementById('mdv-gcal-auth-view');
  const gcalEventsViewEl = document.getElementById('mdv-gcal-events-view');
  const gcalRangeSelect = document.getElementById('mdv-gcal-range-select');
  const gcalUserBadgeEl = document.getElementById('mdv-gcal-user-badge');
  const gcalSearchInput = document.getElementById('mdv-gcal-search');
  const gcalSearchClearBtn = document.getElementById('mdv-gcal-search-clear');
  const gcalErrorEl = document.getElementById('mdv-gcal-error');
  const gcalLoadingEl = document.getElementById('mdv-gcal-loading');
  const gcalEmptyEl = document.getElementById('mdv-gcal-empty');
  const gcalListEl = document.getElementById('mdv-gcal-list');

  const gmailCountChipEl = document.getElementById('mdv-gmail-count-chip');
  const gmailRefreshBtn = document.getElementById('mdv-gmail-refresh');
  const gmailSettingsBtn = document.getElementById('mdv-gmail-settings-btn');
  const gmailAuthViewEl = document.getElementById('mdv-gmail-auth-view');
  const gmailMessagesViewEl = document.getElementById('mdv-gmail-messages-view');
  const gmailFilterSelect = document.getElementById('mdv-gmail-filter-select');
  const gmailUserBadgeEl = document.getElementById('mdv-gmail-user-badge');
  const gmailSearchInput = document.getElementById('mdv-gmail-search');
  const gmailSearchClearBtn = document.getElementById('mdv-gmail-search-clear');
  const gmailQueryBtn = document.getElementById('mdv-gmail-query-btn');
  const gmailErrorEl = document.getElementById('mdv-gmail-error');
  const gmailLoadingEl = document.getElementById('mdv-gmail-loading');
  const gmailEmptyEl = document.getElementById('mdv-gmail-empty');
  const gmailListEl = document.getElementById('mdv-gmail-list');
  const gmailMoreWrapEl = document.getElementById('mdv-gmail-more-wrap');
  const gmailLoadMoreBtn = document.getElementById('mdv-gmail-load-more');

  // GitHub Projects, Branches & PRs elements
  const ghCountChipEl = document.getElementById('mdv-gh-count-chip');
  const ghRefreshBtn = document.getElementById('mdv-gh-refresh');
  const ghSettingsBtn = document.getElementById('mdv-gh-settings-btn');
  const ghAuthViewEl = document.getElementById('mdv-gh-auth-view');
  const ghBranchesViewEl = document.getElementById('mdv-gh-branches-view');
  const ghAccountStatusEl = document.getElementById('mdv-gh-account-status');
  const ghOpenTokensBtn = document.getElementById('mdv-gh-open-tokens-btn');
  const ghTokenInput = document.getElementById('mdv-gh-token');
  const ghAuthErrorEl = document.getElementById('mdv-gh-auth-error');
  const ghConnectBtn = document.getElementById('mdv-gh-connect-btn');
  const ghBackBtn = document.getElementById('mdv-gh-back-btn');
  const ghDisconnectBtn = document.getElementById('mdv-gh-disconnect-btn');
  const ghProjectSelect = document.getElementById('mdv-gh-project-select');
  const ghPrFilterSelect = document.getElementById('mdv-gh-pr-filter-select');
  const ghUserBadgeEl = document.getElementById('mdv-gh-user-badge');
  const ghAuthorScrollEl = document.getElementById('mdv-gh-author-scroll');
  const ghAuthorTabsEl = document.getElementById('mdv-gh-author-tabs');
  const ghSearchInput = document.getElementById('mdv-gh-search');
  const ghSearchClearBtn = document.getElementById('mdv-gh-search-clear');
  const ghErrorEl = document.getElementById('mdv-gh-error');
  const ghLoadingEl = document.getElementById('mdv-gh-loading');
  const ghEmptyEl = document.getElementById('mdv-gh-empty');
  const ghListEl = document.getElementById('mdv-gh-list');

  // ClickUp & Task Terminal elements
  const termParkEl = document.getElementById('mdv-term-park');
  const termEmptyEl = document.getElementById('mdv-term-empty');
  const termEmptyMsgEl = document.getElementById('mdv-term-empty-msg');
  const termNewDefaultBtn = document.getElementById('mdv-term-new-default');
  const cuCountChipEl = document.getElementById('mdv-cu-count-chip');
  const cuRefreshBtn = document.getElementById('mdv-cu-refresh');
  const cuSettingsBtn = document.getElementById('mdv-cu-settings-btn');
  const cuAuthViewEl = document.getElementById('mdv-cu-auth-view');
  const cuTasksViewEl = document.getElementById('mdv-cu-tasks-view');
  const cuOpenAppsBtn = document.getElementById('mdv-cu-open-apps-btn');
  const cuTokenInput = document.getElementById('mdv-cu-token');
  const cuAuthErrorEl = document.getElementById('mdv-cu-auth-error');
  const cuConnectBtn = document.getElementById('mdv-cu-connect-btn');
  const cuBackTasksBtn = document.getElementById('mdv-cu-back-tasks-btn');
  const cuDisconnectBtn = document.getElementById('mdv-cu-disconnect-btn');
  const cuTeamSelect = document.getElementById('mdv-cu-team-select');
  const cuAreaSelect = document.getElementById('mdv-cu-area-select');
  const cuGroupSelect = document.getElementById('mdv-cu-group-select');
  const cuUserBadgeEl = document.getElementById('mdv-cu-user-badge');
  const cuAssigneeScrollEl = document.getElementById('mdv-cu-assignee-scroll');
  const cuAssigneeTabsEl = document.getElementById('mdv-cu-assignee-tabs');
  const cuSearchInput = document.getElementById('mdv-cu-search');
  const cuSearchClearBtn = document.getElementById('mdv-cu-search-clear');
  const cuLookupBtn = document.getElementById('mdv-cu-lookup-btn');
  const cuTasksErrorEl = document.getElementById('mdv-cu-tasks-error');
  const cuLoadingEl = document.getElementById('mdv-cu-loading');
  const cuEmptyEl = document.getElementById('mdv-cu-empty');
  const cuTaskListEl = document.getElementById('mdv-cu-task-list');
  const cuMoreWrapEl = document.getElementById('mdv-cu-more-wrap');
  const cuLoadMoreBtn = document.getElementById('mdv-cu-load-more');

  // Search bar elements
  const searchBarEl = document.getElementById('mdv-search-bar');
  const searchInputEl = document.getElementById('mdv-search-input');
  const searchCountEl = document.getElementById('mdv-search-count');
  const searchPrevBtn = document.getElementById('mdv-search-prev');
  const searchNextBtn = document.getElementById('mdv-search-next');
  const searchCloseBtn = document.getElementById('mdv-search-close');

  // Vim HUD & Optional Music Widget elements
  const vimPosEl = document.getElementById('mdv-vim-pos');
  const vimKeysEl = document.getElementById('mdv-vim-keys');
  const vimToastEl = document.getElementById('mdv-vim-toast');
  const musicWidgetEl = document.getElementById('mdv-music-widget');
  const musicCollapseBtn = document.getElementById('mdv-music-collapse-btn');
  const musicTitleEl = document.getElementById('mdv-music-title');
  const musicArtistEl = document.getElementById('mdv-music-artist');
  const musicHideBtn = document.getElementById('mdv-music-hide-btn');
  const musicProgressBarEl = document.getElementById('mdv-music-progress-bar');

  // Optional Resizable Bottom-Right Mini Browser / YouTube Viewer elements
  const miniBrowserEl = document.getElementById('mdv-mini-browser');
  const mbRestorePillBtn = document.getElementById('mdv-mb-restore-pill');
  const mbRestoreLabelEl = document.getElementById('mdv-mb-restore-label');
  const mbHoverStripEl = document.getElementById('mdv-mb-hover-strip');
  const mbTopbarEl = miniBrowserEl?.querySelector('.mdv-mb-topbar') || null;
  const mbHomeBtn = document.getElementById('mdv-mb-home-btn');
  const mbBackBtn = document.getElementById('mdv-mb-back-btn');
  const mbFwdBtn = document.getElementById('mdv-mb-fwd-btn');
  const mbFormEl = document.getElementById('mdv-mb-form');
  const mbInputEl = document.getElementById('mdv-mb-input');
  const mbBorderlessBtn = document.getElementById('mdv-mb-borderless-btn');
  const mbDockBtn = document.getElementById('mdv-mb-dock-btn');
  const mbReloadBtn = document.getElementById('mdv-mb-reload-btn');
  const mbExtBtn = document.getElementById('mdv-mb-ext-btn');
  const mbFullBtn = document.getElementById('mdv-mb-full-btn');
  const mbMinBtn = document.getElementById('mdv-mb-min-btn');
  const mbCloseBtn = document.getElementById('mdv-mb-close-btn');
  const mbStageEl = document.getElementById('mdv-mb-stage');
  const mbHomeViewEl = document.getElementById('mdv-mb-home');
  const mbFrameEl = document.getElementById('mdv-mb-frame');
  const mbSideDockSlotEl = document.getElementById('mdv-side-dock-slot');

  const initCfg = window.__MDV_INITIAL__ || {};
  const isMacPlatform =
    initCfg.platform === 'macos' || /Mac|iPhone|iPad/i.test(navigator.platform || '');
  const sc = (winLabel, macLabel) => (isMacPlatform ? macLabel : winLabel);

  function applyPlatformShortcutLabels() {
    if (!isMacPlatform) return;
    if (btnHome) {
      btnHome.title = 'Cambiar Home Local / Instabox (⌘L)';
    }
    if (termTabAddBtn) {
      termTabAddBtn.title = 'Nueva pestaña (⌘N)';
    }
    if (btnTermNewTabMenu) {
      btnTermNewTabMenu.title = 'Abrir nueva pestaña de terminales (⌘N)';
    }
    if (termNewTabKbdEl) {
      termNewTabKbdEl.textContent = '⌘N';
    }
    if (btnTermV) {
      btnTermV.title = 'Dividir Terminal a la derecha (⌘D o ⌘R)';
      const k = btnTermV.querySelector('.mdv-kbd');
      if (k) k.textContent = '⌘D';
    }
    if (btnTermH) {
      btnTermH.title = 'Dividir Terminal abajo (⌘⇧D o ⌘E)';
      const k = btnTermH.querySelector('.mdv-kbd');
      if (k) k.textContent = '⌘⇧D';
    }
    if (btnTermZoomMenu) {
      btnTermZoomMenu.title = 'Maximizar o restaurar terminal actual (⌘⏎)';
      const k = btnTermZoomMenu.querySelector('.mdv-kbd');
      if (k) k.textContent = '⌘⏎';
    }
    document.getElementById('mdv-md-open-btn')?.setAttribute('title', 'Abrir un archivo Markdown junto a la terminal (⌘O)');
    document.querySelectorAll('[data-top-tab="clickup"]').forEach((el) => {
      el.title = 'Abrir tab Clickup (⌘1)';
    });
    document.querySelectorAll('[data-top-tab="calendar"]').forEach((el) => {
      el.title = 'Abrir tab Google Calendar (⌘2)';
    });
    document.querySelectorAll('[data-top-tab="mail"]').forEach((el) => {
      el.title = 'Abrir tab Gmail (⌘3)';
    });
    document.querySelectorAll('[data-top-tab="github"]').forEach((el) => {
      el.title = 'Abrir tab GitHub (⌘4)';
    });
    if (btnToggleSideZone) {
      btnToggleSideZone.title = 'Mostrar/ocultar panel lateral (⌘B)';
    }
    if (btnSearch) {
      btnSearch.title = 'Buscar en documento (⌘F o /)';
    }
    if (btnSettings) {
      btnSettings.title = 'Preferencias y ayuda (⌘,)';
    }
    if (btnWinClose) {
      btnWinClose.title = 'Cerrar (⌘Q)';
    }
  }
  const initialHtml = initialHtmlHolder ? initialHtmlHolder.innerHTML : '';
  initialHtmlHolder?.remove();

  const OSGlobal = window.OverlayScrollbarsGlobal;
  const OverlayScrollbars = OSGlobal?.OverlayScrollbars;
  if (OverlayScrollbars && OSGlobal?.ClickScrollPlugin) {
    OverlayScrollbars.plugin(OSGlobal.ClickScrollPlugin);
  }

  const OS_MAIN_OPTS = {
    overflow: { x: 'scroll', y: 'scroll' },
    scrollbars: { theme: 'os-theme-mdv', autoHide: 'scroll', autoHideDelay: 650, clickScroll: true }
  };
  const OS_SIDE_OPTS = {
    overflow: { x: 'scroll', y: 'scroll' },
    scrollbars: { theme: 'os-theme-mdv', autoHide: 'leave', autoHideDelay: 350, clickScroll: true }
  };
  const OS_BLOCK_OPTS = {
    overflow: { x: 'scroll', y: 'hidden' },
    scrollbars: { theme: 'os-theme-mdv', autoHide: 'leave', autoHideDelay: 300, clickScroll: true }
  };

  function bindHorizontalWheel(osInstanceOrEl) {
    const vp = osInstanceOrEl?.elements ? osInstanceOrEl.elements().viewport : osInstanceOrEl;
    if (!vp) return;
    vp.addEventListener(
      'wheel',
      (e) => {
        if (Math.abs(e.deltaY) > Math.abs(e.deltaX) && vp.scrollWidth > vp.clientWidth + 2) {
          e.preventDefault();
          vp.scrollLeft += e.deltaY;
        }
      },
      { passive: false }
    );
  }

  function initHorizontalBlockScrollbars(scope) {
    if (window.hljs && scope) {
      scope.querySelectorAll('.mdv-code-card pre code:not([data-highlighted])').forEach((el) => {
        try { window.hljs.highlightElement(el); } catch {}
      });
    }
    if (window.katex && scope) {
      scope.querySelectorAll('[data-math]:not([data-math-rendered])').forEach((el) => {
        try {
          const expr = el.getAttribute('data-math') || '';
          const displayMode = el.classList.contains('mdv-math-block');
          window.katex.render(expr, el, { displayMode, throwOnError: false });
          el.setAttribute('data-math-rendered', '1');
        } catch {}
      });
    }
    if (!OverlayScrollbars || !scope) return;
    scope
      .querySelectorAll('.mdv-code-card pre, .mdv-table-wrap, .mdv-mermaid-stage, .mdv-mermaid-raw, .mdv-math-block')
      .forEach((el) => OverlayScrollbars(el, OS_BLOCK_OPTS));
  }

  const filesScrollEl = document.getElementById('mdv-files-scroll');
  const tocScrollEl = document.getElementById('mdv-toc-scroll');
  const cuScrollEl = document.getElementById('mdv-cu-scroll');
  const gcalScrollEl = document.getElementById('mdv-gcal-scroll');
  const gmailScrollEl = document.getElementById('mdv-gmail-scroll');
  const ghScrollEl = document.getElementById('mdv-gh-scroll');
  const modalScrollEl = document.getElementById('mdv-modal-scroll');
  let cuAssigneeOs = null;
  let ghAuthorOs = null;
  if (OverlayScrollbars) {
    if (filesScrollEl) OverlayScrollbars(filesScrollEl, OS_SIDE_OPTS);
    if (tocScrollEl) OverlayScrollbars(tocScrollEl, OS_SIDE_OPTS);
    if (cuScrollEl) OverlayScrollbars(cuScrollEl, OS_MAIN_OPTS);
    if (cuAuthViewEl) OverlayScrollbars(cuAuthViewEl, OS_MAIN_OPTS);
    if (gcalScrollEl) OverlayScrollbars(gcalScrollEl, OS_MAIN_OPTS);
    if (gcalAuthViewEl) OverlayScrollbars(gcalAuthViewEl, OS_MAIN_OPTS);
    if (gmailScrollEl) OverlayScrollbars(gmailScrollEl, OS_MAIN_OPTS);
    if (gmailAuthViewEl) OverlayScrollbars(gmailAuthViewEl, OS_MAIN_OPTS);
    if (ghScrollEl) OverlayScrollbars(ghScrollEl, OS_MAIN_OPTS);
    if (ghAuthViewEl) OverlayScrollbars(ghAuthViewEl, OS_MAIN_OPTS);
    if (cuAssigneeScrollEl) {
      cuAssigneeOs = OverlayScrollbars(cuAssigneeScrollEl, OS_BLOCK_OPTS);
      bindHorizontalWheel(cuAssigneeOs);
    }
    if (ghAuthorScrollEl) {
      ghAuthorOs = OverlayScrollbars(ghAuthorScrollEl, OS_BLOCK_OPTS);
      bindHorizontalWheel(ghAuthorOs);
    }
    if (mdToolbarEl) bindHorizontalWheel(OverlayScrollbars(mdToolbarEl, OS_BLOCK_OPTS));
    if (cuToolbarEl) bindHorizontalWheel(OverlayScrollbars(cuToolbarEl, OS_BLOCK_OPTS));
    if (gcalToolbarEl) bindHorizontalWheel(OverlayScrollbars(gcalToolbarEl, OS_BLOCK_OPTS));
    if (gmailToolbarEl) bindHorizontalWheel(OverlayScrollbars(gmailToolbarEl, OS_BLOCK_OPTS));
    if (ghToolbarEl) bindHorizontalWheel(OverlayScrollbars(ghToolbarEl, OS_BLOCK_OPTS));
    if (modalScrollEl) {
      OverlayScrollbars(modalScrollEl, {
        overflow: { x: 'scroll', y: 'scroll' },
        scrollbars: { theme: 'os-theme-mdv', autoHide: 'leave', autoHideDelay: 350, clickScroll: true }
      });
    }
  }

  // =========================================================================
  // SEPARATED DUAL INFINITE TREES + SIDE PANEL TABS:
  //   Left (Main): termRootTree (WSL Terminals inside #mdv-term-zone)
  //   Right Tabs:  [Markdown: mdRootTree] | [Clickup: OAuth + Tasks]
  // =========================================================================
  let nextNodeSeq = 1;
  let mdRootTree = null;
  let termRootTree = null;
  const mdPanes = new Map(); // id -> MarkdownPane
  const termPanes = new Map(); // id -> TerminalPane

  // Workspace tabs: each tab owns its own split tree (terminals + Markdown panes) & focus state
  const workspaceTabs = []; // { id, title, customTitle, rootTree, focusedTermPaneId, focusedMdPaneId, zoomedTermPaneId }
  let activeWorkspaceTabId = '';
  let nextTabSeq = 1;
  let editingWorkspaceTabId = '';

  let focusedMdPaneId = null;
  let focusedTermPaneId = null;
  let zoomedTermPaneId = null;
  let focusZone = 'terminal'; // 'terminal' | 'files' | 'markdown' | 'clickup'
  let activeSideTab = 'clickup'; // 'clickup' | 'calendar' | 'mail'
  let treeCursorEl = null;
  let syncScroll = false;
  let isSyncingScroll = false;
  const FONT_PT_OPTIONS = [6, 6.5, 7, 7.5, 8, 8.5, 9, 9.5, 10, 10.5, 11, 11.5, 12, 13, 14, 15, 16, 18, 20];
  const UI_SCALE_OPTIONS = [80, 85, 90, 95, 100, 105, 110, 115, 125, 135];

  function snapToNearestUiScale(rawScale) {
    const n = Number(rawScale);
    if (!Number.isFinite(n) || n <= 0) return 100;
    let best = UI_SCALE_OPTIONS[0];
    let bestDiff = Math.abs(n - best);
    for (const opt of UI_SCALE_OPTIONS) {
      const d = Math.abs(n - opt);
      if (d < bestDiff) {
        best = opt;
        bestDiff = d;
      }
    }
    return best;
  }

  let uiScale = (() => {
    const saved = localStorage.getItem('mdv-ui-scale');
    if (saved != null && saved !== '') return snapToNearestUiScale(Number(saved));
    if (typeof initCfg.defaultUiScale === 'number' && initCfg.defaultUiScale > 0) {
      return snapToNearestUiScale(initCfg.defaultUiScale);
    }
    return 100;
  })();

  function snapToNearestPt(rawPt) {
    const n = Number(rawPt);
    if (!Number.isFinite(n) || n <= 0) return 11;
    let best = FONT_PT_OPTIONS[0];
    let bestDiff = Math.abs(n - best);
    for (const opt of FONT_PT_OPTIONS) {
      const d = Math.abs(n - opt);
      if (d < bestDiff) {
        best = opt;
        bestDiff = d;
      }
    }
    return best;
  }

  let fontPt = (() => {
    const savedPt = localStorage.getItem('mdv-font-pt');
    if (savedPt != null && savedPt !== '') return snapToNearestPt(Number(savedPt));
    if (typeof initCfg.defaultFontPt === 'number' && initCfg.defaultFontPt !== 11) {
      return snapToNearestPt(initCfg.defaultFontPt);
    }
    const legacyZoom = Number(localStorage.getItem('mdv-zoom') || initCfg.defaultZoom || 100);
    if (Number.isFinite(legacyZoom) && legacyZoom !== 100) {
      return snapToNearestPt((11 * legacyZoom) / 100);
    }
    return snapToNearestPt(initCfg.defaultFontPt || 11);
  })();
  let zoomPercent = Math.round((fontPt / 11) * 100);
  let reloadPillTimer = null;
  let toastTimer = null;

  // ClickUp runtime state + Task -> Terminal map
  const taskTerminals = new Map(); // taskId -> paneId
  const cuState = {
    connected: Boolean(initCfg.clickup?.connected),
    hasSavedToken: Boolean(initCfg.clickup?.hasSavedToken),
    selectedTeamId: initCfg.clickup?.selectedTeamId || '',
    currentUserId: null,
    areaFilter: localStorage.getItem('mdv-cu-area') || 'all',
    assigneeFilter: localStorage.getItem('mdv-cu-assignee') || 'all', // 'all' | 'unassigned' | String(userId)
    groupBy: (() => {
      const saved = localStorage.getItem('mdv-cu-group-by');
      return saved === 'assignee' || saved === 'creator' ? saved : 'status';
    })(), // 'status' | 'assignee' | 'creator'
    collapsedGroups: (() => {
      try {
        const parsed = JSON.parse(localStorage.getItem('mdv-cu-collapsed-groups') || '[]');
        return new Set(Array.isArray(parsed) ? parsed.filter((x) => typeof x === 'string') : []);
      } catch {
        return new Set();
      }
    })(),
    page: 0,
    hasMore: false,
    tasks: [],
    pinnedTasks: new Map(), // taskId -> task (looked up by ID)
    prsByTask: new Map(), // taskId -> GitHubPrSummary[]
    claudeSessionsByTask: new Map(), // taskId -> ClaudeTaskSessionSummary[]
    spaceTagsBySpaceId: new Map(), // spaceId -> ClickUpTagSummary[]
    lookupLoading: false,
    lastLookupKey: '',
    selectedIdx: -1,
    showingSettings: false,
    loadedOnce: false,
    loading: false
  };

  function isGoogleCalendarItemKey(id) {
    return String(id || '').startsWith('gcal:');
  }
  function isGmailItemKey(id) {
    return String(id || '').startsWith('gmail:');
  }
  function isGitHubItemKey(id) {
    return String(id || '').startsWith('gh:');
  }
  function isGoogleItemKey(id) {
    return isGoogleCalendarItemKey(id) || isGmailItemKey(id);
  }
  function isNonClickUpItemKey(id) {
    return isGoogleItemKey(id) || isGitHubItemKey(id);
  }

  const ghState = {
    connected: Boolean(initCfg.github?.connected),
    hasSavedToken: Boolean(initCfg.github?.hasSavedToken),
    tokenSource: '',
    viewer: { login: '', name: '' },
    projectFilter: localStorage.getItem('mdv-gh-project') || 'all',
    prFilter: (() => {
      const saved = localStorage.getItem('mdv-gh-pr-filter');
      return ['active', 'with_pr', 'without_pr', 'all'].includes(saved) ? saved : 'active';
    })(),
    authorFilter: localStorage.getItem('mdv-gh-author') || 'team', // 'team' | 'mine' | authorKey
    collapsedGroups: (() => {
      try {
        const parsed = JSON.parse(localStorage.getItem('mdv-gh-collapsed-groups') || '[]');
        return new Set(Array.isArray(parsed) ? parsed.filter((x) => typeof x === 'string') : []);
      } catch {
        return new Set();
      }
    })(),
    projects: [],
    branches: [],
    authors: [],
    pinnedBranches: new Map(), // itemKey -> branchObj
    selectedIdx: -1,
    showingSettings: false,
    loadedOnce: false,
    loading: false
  };

  const googleState = {
    connected: Boolean(initCfg.google?.connected),
    hasClientCredentials: Boolean(initCfg.google?.hasClientCredentials),
    credentialsSource: initCfg.google?.credentialsSource || '',
    defaultClientJsonPath: initCfg.google?.defaultClientJsonPath || '',
    email: initCfg.google?.email || '',
    name: initCfg.google?.name || '',
    showingSettings: false,
    connecting: false,
    authError: '',
    calendar: {
      range: localStorage.getItem('mdv-gcal-range') || 'upcoming',
      events: [],
      pinnedEvents: new Map(), // itemKey -> event
      selectedIdx: -1,
      loadedOnce: false,
      loading: false
    },
    gmail: {
      filter: localStorage.getItem('mdv-gmail-filter') || 'inbox',
      serverQuery: '',
      messages: [],
      pinnedMessages: new Map(), // itemKey -> message
      nextPageToken: '',
      selectedIdx: -1,
      loadedOnce: false,
      loading: false
    }
  };

  function getWorkspaceTabById(tabId) {
    if (!tabId) return null;
    return workspaceTabs.find((t) => t.id === tabId) || null;
  }

  function getActiveWorkspaceTab() {
    return getWorkspaceTabById(activeWorkspaceTabId) || workspaceTabs[0] || null;
  }

  function ensureDefaultWorkspaceTab({ id = '', title = '', customTitle = false } = {}) {
    if (workspaceTabs.length > 0) {
      if (!activeWorkspaceTabId) {
        activeWorkspaceTabId = workspaceTabs[0].id;
      }
      return getActiveWorkspaceTab();
    }
    let tabId = String(id || '').trim();
    if (tabId) {
      const m = /^tab-(\d+)$/.exec(tabId);
      if (m) {
        const n = Number(m[1]);
        if (Number.isFinite(n) && n >= nextTabSeq) nextTabSeq = n + 1;
      }
    } else {
      tabId = `tab-${nextTabSeq++}`;
    }
    const tab = {
      id: tabId,
      title: String(title || '').trim(),
      customTitle: Boolean(customTitle && String(title || '').trim()),
      rootTree: null,
      focusedTermPaneId: null,
      focusedMdPaneId: null,
      zoomedTermPaneId: null
    };
    workspaceTabs.push(tab);
    activeWorkspaceTabId = tab.id;
    return tab;
  }

  function syncActiveTabRecordFromGlobals() {
    const cur = getActiveWorkspaceTab();
    if (!cur) return null;
    cur.rootTree = termRootTree;
    cur.focusedTermPaneId = focusedTermPaneId;
    cur.focusedMdPaneId = focusedMdPaneId;
    cur.zoomedTermPaneId = zoomedTermPaneId;
    return cur;
  }

  function isPaneParkedOffTab(pane) {
    return Boolean(
      pane && pane.tabId && activeWorkspaceTabId && pane.tabId !== activeWorkspaceTabId
    );
  }

  function isPaneEffectivelyHidden(pane) {
    return Boolean(!pane || pane.isHidden || isPaneParkedOffTab(pane));
  }

  function visibleMdPanes() {
    return Array.from(mdPanes.values()).filter(
      (p) => !activeWorkspaceTabId || !p.tabId || p.tabId === activeWorkspaceTabId
    );
  }

  function activeMdPane() {
    const focused = mdPanes.get(focusedMdPaneId);
    if (focused && (!activeWorkspaceTabId || !focused.tabId || focused.tabId === activeWorkspaceTabId)) {
      return focused;
    }
    return visibleMdPanes()[0] || null;
  }

  function visibleTermPanes() {
    return Array.from(termPanes.values()).filter((p) => !isPaneEffectivelyHidden(p));
  }

  function activeTermPane() {
    const focused = termPanes.get(focusedTermPaneId);
    if (focused && !isPaneEffectivelyHidden(focused)) return focused;
    return visibleTermPanes()[0] || null;
  }

  // v2.8+: el árbol de splits de cada pestaña mezcla terminales y paneles Markdown.
  function treePaneMap() {
    const m = new Map();
    for (const [k, v] of termPanes) if (!isPaneEffectivelyHidden(v)) m.set(k, v);
    for (const [k, v] of mdPanes) {
      if (!activeWorkspaceTabId || !v.tabId || v.tabId === activeWorkspaceTabId) {
        m.set(k, v);
      }
    }
    return m;
  }

  function firstTermLeaf(node) {
    if (!node) return null;
    if (node.type === 'pane') return node.kind === 'markdown' ? null : node;
    return firstTermLeaf(node.first) || firstTermLeaf(node.second);
  }

  function syncTerminalZoomUi() {
    const visTerms = visibleTermPanes();
    if (zoomedTermPaneId) {
      const zPane = termPanes.get(zoomedTermPaneId);
      if (!zPane || zPane.isHidden || visTerms.length <= 1) {
        zoomedTermPaneId = null;
      }
    }
    if (termZoneEl) {
      if (zoomedTermPaneId) {
        termZoneEl.setAttribute('data-zoomed-pane', zoomedTermPaneId);
      } else {
        termZoneEl.removeAttribute('data-zoomed-pane');
      }
    }
    for (const [id, p] of termPanes.entries()) {
      const isZoomed = id === zoomedTermPaneId;
      p.section.classList.toggle('is-zoomed', isZoomed);
      const zBtn = p.zoomBtnEl;
      if (zBtn) {
        zBtn.classList.toggle('is-active', isZoomed);
        zBtn.setAttribute('aria-pressed', isZoomed ? 'true' : 'false');
        zBtn.title = isZoomed
          ? `Restaurar vista dividida de terminales (${sc('Ctrl+Shift+X', '⌘⏎')})`
          : `Maximizar terminal al tamaño completo (${sc('Ctrl+Shift+X', '⌘⏎')})`;
      }
    }
    if (btnTermZoomMenu) {
      btnTermZoomMenu.hidden = visTerms.length <= 1;
    }
    if (termZoomMenuLabelEl) {
      termZoomMenuLabelEl.textContent = zoomedTermPaneId
        ? 'Restaurar vista dividida'
        : 'Maximizar terminal';
    }
  }

  let unzoomRepaintRaf = 0;
  function schedulePostUnzoomRepaint() {
    if (unzoomRepaintRaf) cancelAnimationFrame(unzoomRepaintRaf);
    unzoomRepaintRaf = requestAnimationFrame(() => {
      unzoomRepaintRaf = 0;
      fitAllTerminals(false, { repaint: true });
    });
  }

  function clearZoomedTerminalPane({ fit = true } = {}) {
    if (!zoomedTermPaneId) return false;
    zoomedTermPaneId = null;
    syncTerminalZoomUi();
    schedulePostUnzoomRepaint();
    if (fit) {
      setTimeout(() => fitAllTerminals(false, { repaint: true }), 65);
    }
    return true;
  }

  function toggleZoomTerminalPane(targetPaneId = null) {
    const pane =
      (targetPaneId ? termPanes.get(targetPaneId) : null) ||
      (focusedTermPaneId ? termPanes.get(focusedTermPaneId) : null) ||
      activeTermPane();
    if (!pane || pane.isHidden) return;

    if (zoomedTermPaneId === pane.id) {
      zoomedTermPaneId = null;
      syncTerminalZoomUi();
      setFocusZone('terminal', pane.id, false);
      requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
      setTimeout(() => fitAllTerminals(false, { repaint: true }), 65);
      showToast('Vista dividida restaurada');
      return;
    }

    if (visibleTermPanes().length <= 1) {
      setFocusZone('terminal', pane.id, false);
      showToast('La terminal ya ocupa todo el espacio');
      return;
    }

    zoomedTermPaneId = pane.id;
    syncTerminalZoomUi();
    setFocusZone('terminal', pane.id, false);
    requestAnimationFrame(() => {
      pane.fitTerminal(false, { repaint: true });
    });
    showToast(`Terminal maximizada (${sc('Ctrl+Shift+X', '⌘⏎')} para restaurar)`);
  }

  const TAB_NAMING_MODES = new Set(['auto', 'claude', 'folder', 'manual']);
  function normalizeTabNamingMode(raw) {
    const v = String(raw || '').trim().toLowerCase();
    return TAB_NAMING_MODES.has(v) ? v : 'auto';
  }
  let currentTabNamingMode = normalizeTabNamingMode(
    initCfg.defaultTabNamingMode || localStorage.getItem('mdv-tab-naming-mode') || 'auto'
  );
  let tabNamingCombobox = null;

  function cleanClaudeTabTitle(raw) {
    let s = String(raw || '').trim();
    if (!s) return '';
    // Strip leading Claude Code TUI status/spinner glyphs (✳, braille spinners ⠐-⠏, bullets, etc.)
    s = s.replace(/^[\u2800-\u28ff✳✽✻✶✢·•⏳●○◉◌◆◇▶▸\s]+/u, '').trim();
    if (!s) return '';
    const low = s.toLowerCase();
    if (
      low === 'claude' ||
      low === 'claude code' ||
      low === 'zsh' ||
      low === 'bash' ||
      low === 'fish' ||
      low === 'sh' ||
      low === 'pwsh' ||
      low === 'powershell' ||
      low === 'cmd' ||
      low === 'terminales'
    ) {
      return '';
    }
    // Reject classic shell user@host:dir or bare filesystem path titles
    if (/^[^\s@]+@[^\s:]+:\s*[^\s]+/.test(s)) return '';
    if (/^(?:~\/|\/[A-Za-z0-9._-]|C:\\)/i.test(s) && !s.includes(' ')) return '';
    if (s.length > 42) {
      return `${s.slice(0, 41).trimEnd()}…`;
    }
    return s;
  }

  function applyTabNamingMode(mode, persist = true) {
    const nextMode = normalizeTabNamingMode(mode);
    currentTabNamingMode = nextMode;
    if (tabNamingSelect) tabNamingSelect.value = nextMode;
    tabNamingCombobox?.syncFromSelect();
    try {
      localStorage.setItem('mdv-tab-naming-mode', nextMode);
    } catch {}
    renderWorkspaceTabBar();
    if (persist) {
      fetch('/api/prefs', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ tab_naming_mode: nextMode })
      }).catch(() => {});
    }
  }

  function resolveTabClaudeSessionTitle(tabTerms, primaryTerm) {
    const ordered = primaryTerm
      ? [primaryTerm, ...tabTerms.filter((p) => p !== primaryTerm)]
      : tabTerms;
    for (const p of ordered) {
      const fromResolved = cleanClaudeTabTitle(p.claudeSessionTitle);
      if (fromResolved) return fromResolved;
      if (p.claudeActive || p.claudeState !== 'none' || p.claudeWatchSince > 0) {
        const fromOsc = cleanClaudeTabTitle(p.lastOscTitle);
        if (fromOsc) return fromOsc;
      }
    }
    return '';
  }

  function deriveWorkspaceTabDisplayTitle(tab, index = 0) {
    const defaultLabel = index === 0 ? 'Terminales' : `Term ${index + 1}`;
    if (!tab) return defaultLabel;
    if (tab.customTitle && tab.title) return tab.title;

    const mode = currentTabNamingMode;
    if (mode === 'manual') {
      return tab.title || defaultLabel;
    }

    const isAct = tab.id === activeWorkspaceTabId;
    const tabTerms = Array.from(termPanes.values()).filter(
      (p) => (p.tabId || activeWorkspaceTabId) === tab.id && !p.isHidden
    );
    const prefTermId = isAct ? focusedTermPaneId : tab.focusedTermPaneId;
    const primaryTerm =
      (prefTermId && tabTerms.find((p) => p.id === prefTermId)) || tabTerms[0] || null;

    if (mode === 'claude') {
      const claudeTitle = resolveTabClaudeSessionTitle(tabTerms, primaryTerm);
      if (claudeTitle) return claudeTitle;
    }

    if (workspaceTabs.length <= 1) return 'Terminales';

    if (primaryTerm) {
      if (mode !== 'folder' && primaryTerm.taskMeta) {
        return primaryTerm.taskMeta.code || primaryTerm.taskMeta.name || defaultLabel;
      }
      if (primaryTerm.worktreeMeta) {
        return `⎇ ${primaryTerm.worktreeMeta.code || primaryTerm.worktreeMeta.repo || 'worktree'}`;
      }
      if (primaryTerm.instabox) {
        return `☁ ${primaryTerm.instabox}`;
      }
      const rawDir = primaryTerm.liveCwd || primaryTerm.cwd || '';
      if (rawDir) {
        const homeDir = initCfg.workspaceDir || initCfg.localLaunchDir || '';
        const normRaw = normalizeComparablePath(rawDir);
        const normHome = homeDir ? normalizeComparablePath(homeDir) : '';
        if (!normHome || normRaw !== normHome) {
          const shortDir = rawDir.split(/[/\\]/).filter(Boolean).pop() || '';
          if (shortDir) return shortDir;
        }
      }
    }

    const tabMds = Array.from(mdPanes.values()).filter(
      (m) => (m.tabId || activeWorkspaceTabId) === tab.id
    );
    if (tabMds.length > 0 && tabTerms.length === 0) {
      const prefMdId = isAct ? focusedMdPaneId : tab.focusedMdPaneId;
      const primaryMd =
        (prefMdId && tabMds.find((m) => m.id === prefMdId)) || tabMds[0];
      const name = (primaryMd.relPath || primaryMd.filePath || '').split(/[/\\]/).filter(Boolean).pop();
      if (name) return name;
    }

    if (mode !== 'folder') {
      const hiddenTaskTerm = Array.from(termPanes.values()).find(
        (p) => (p.tabId || activeWorkspaceTabId) === tab.id && p.isHidden && p.taskMeta
      );
      if (hiddenTaskTerm?.taskMeta) {
        return hiddenTaskTerm.taskMeta.code || hiddenTaskTerm.taskMeta.name || defaultLabel;
      }
    }

    return tab.title || defaultLabel;
  }

  function renderWorkspaceTabBar() {
    if (!termTabsEl || !termTabBarEl) return;
    termTabBarEl.setAttribute('data-tab-count', String(Math.max(1, workspaceTabs.length)));
    termTabBarEl.classList.toggle(
      'is-zone-active',
      focusZone === 'terminal' || focusZone === 'markdown'
    );
    if (editingWorkspaceTabId) return;

    const html = workspaceTabs
      .map((tab, idx) => {
        const isAct = tab.id === activeWorkspaceTabId;
        const tabTerms = Array.from(termPanes.values()).filter(
          (p) => (p.tabId || activeWorkspaceTabId) === tab.id
        );
        const visTermsCount = tabTerms.filter((p) => !p.isHidden).length;
        const visMdsCount = Array.from(mdPanes.values()).filter(
          (m) => (m.tabId || activeWorkspaceTabId) === tab.id
        ).length;
        const visPanesCount = visTermsCount + visMdsCount;

        const hasWorking = tabTerms.some((p) => p.claudeState === 'working');
        const hasWaiting = !hasWorking && tabTerms.some((p) => p.claudeState === 'waiting');
        const hasBgDone =
          !hasWorking &&
          !hasWaiting &&
          tabTerms.some((p) => p.bgDone && !isPaneFocusedInForeground(p));

        const stateCls = hasWorking
          ? ' is-claude-working'
          : hasWaiting
            ? ' is-claude-waiting'
            : hasBgDone
              ? ' is-bg-done'
              : '';
        const label = deriveWorkspaceTabDisplayTitle(tab, idx);
        const stateTip = hasWorking
          ? ' · Claude en ejecución'
          : hasWaiting
            ? ' · Claude esperando respuesta'
            : hasBgDone
              ? ' · Proceso finalizado en 2° plano'
              : '';
        const tip = `${label}${visPanesCount > 1 ? ` (${visPanesCount} paneles)` : ''}${stateTip} — Doble clic para renombrar`;
        const glyphHtml =
          idx === 0 ? '<span class="mdv-term-glyph" aria-hidden="true">&gt;_</span>' : '';
        const countBadge =
          visPanesCount > 1
            ? `<span class="mdv-term-tab-count" title="${visPanesCount} paneles abiertos">${visPanesCount}</span>`
            : '';

        return `
          <div class="mdv-term-tab${isAct ? ' is-active' : ''}${stateCls}" role="tab" aria-selected="${isAct ? 'true' : 'false'}" tabindex="${isAct ? '0' : '-1'}" data-ws-tab="${escapeHtmlAttr(tab.id)}" title="${escapeHtmlAttr(tip)}">
            ${glyphHtml}<span class="mdv-term-tab-ind" aria-hidden="true"></span>
            <span class="mdv-term-tab-title" data-ws-tab-title="${escapeHtmlAttr(tab.id)}">${escapeHtmlText(label)}</span>
            ${countBadge}
            <button type="button" class="mdv-term-tab-close" data-ws-tab-close="${escapeHtmlAttr(tab.id)}" title="Cerrar pestaña" aria-label="Cerrar pestaña">✕</button>
          </div>`;
      })
      .join('');

    termTabsEl.innerHTML = html;
  }

  function updateZoneCounts() {
    const visTerms = visibleTermPanes().length;
    const visMds = visibleMdPanes().length;
    mdZoneEl.setAttribute('data-md-count', String(visMds));
    termZoneEl.setAttribute('data-term-count', String(visTerms));
    const effectiveTotalTerms =
      workspaceTabs.length > 1 ? Math.max(2, termPanes.size) : termPanes.size + visMds;
    termZoneEl.setAttribute('data-total-terms', String(Math.max(1, effectiveTotalTerms)));
    if (termEmptyEl) {
      const hasAnyVisibleLeaf = visTerms + visMds > 0;
      termEmptyEl.hidden = hasAnyVisibleLeaf;
      if (!hasAnyVisibleLeaf && termEmptyMsgEl) {
        const hiddenCount = Array.from(termPanes.values()).filter((p) => p.isHidden).length;
        termEmptyMsgEl.textContent =
          hiddenCount > 0
            ? `${hiddenCount} terminal${hiddenCount === 1 ? '' : 'es'} activa${hiddenCount === 1 ? '' : 's'} en 2° plano · haz clic en su tarea para mostrarla`
            : 'Sin terminales abiertas en esta pestaña';
      }
    }
    syncActiveTabRecordFromGlobals();
    syncTerminalZoomUi();
    syncWslTopbarLabel();
    syncBackgroundActivityUi();
    renderWorkspaceTabBar();
    document.querySelectorAll('[data-pane-sync]').forEach((b) => b.classList.toggle('is-active', syncScroll));
  }

  function savePrefs(patch) {
    fetch('/api/prefs', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(patch)
    }).catch(() => {});
  }

  let workspaceRestoring = false;
  let workspaceStateFrozenForRestart = false;
  let saveWsTimer = null;

  function serializeTermPaneRecord(node) {
    const savedLocalCwd =
      node.instabox && !node.dedicatedInstabox
        ? node.localCwd || ''
        : parseInstaboxUri(node.cwd)
          ? node.localCwd || ''
          : node.cwd || node.localCwd || '';
    const isClaudeActive = Boolean(
      !node.dedicatedInstabox && (node.claudeActive || node.pendingAutoResumeClaude)
    );
    const savedSessionId = isClaudeActive
      ? String(
          node.resumedClaudeSessionId || node.pendingAutoResumeClaude?.sessionId || ''
        ).trim()
      : '';
    return {
      type: 'pane',
      id: node.id,
      cwd: savedLocalCwd,
      explicitCwd: Boolean(node.explicitCwd || savedLocalCwd),
      wslDistro: node.dedicatedInstabox ? '' : node.wslDistro || '',
      dedicatedInstabox: Boolean(node.dedicatedInstabox),
      instabox: node.dedicatedInstabox ? node.instabox || null : null,
      remoteCwd: node.dedicatedInstabox ? node.remoteCwd || '' : '',
      taskMeta: node.taskMeta || null,
      worktreeMeta: node.worktreeMeta || null,
      claudeActive: isClaudeActive,
      claudeSessionId: savedSessionId
    };
  }

  function serializeTermTree(node) {
    if (!node) return null;
    if (node.type === 'pane') {
      if (node.kind === 'markdown') {
        return {
          type: 'pane',
          kind: 'markdown',
          id: node.id,
          filePath: node.filePath || '',
          relPath: node.relPath || ''
        };
      }
      return serializeTermPaneRecord(node);
    }
    return {
      type: 'split',
      direction: node.direction === 'horizontal' ? 'horizontal' : 'vertical',
      ratio: typeof node.ratio === 'number' ? node.ratio : 0.5,
      first: serializeTermTree(node.first),
      second: serializeTermTree(node.second)
    };
  }

  function buildWorkspaceStateSnapshot() {
    syncActiveTabRecordFromGlobals();
    const hiddenTerms = [];
    for (const p of termPanes.values()) {
      if (p.isHidden) {
        const rec = serializeTermPaneRecord(p);
        delete rec.type;
        rec.tabId = p.tabId || activeWorkspaceTabId || '';
        hiddenTerms.push(rec);
      }
    }
    const tabs = workspaceTabs.map((t) => ({
      id: t.id,
      title: t.title || '',
      customTitle: Boolean(t.customTitle && t.title),
      focusedTermPaneId: t.focusedTermPaneId || null,
      focusedMdPaneId: t.focusedMdPaneId || null,
      zoomedTermPaneId: t.zoomedTermPaneId || null,
      termTree: serializeTermTree(t.rootTree)
    }));
    const openTaskIds = new Set(taskTerminals.keys());
    for (const p of termPanes.values()) {
      if (p.taskMeta?.id) openTaskIds.add(p.taskMeta.id);
    }
    const pinnedTasks = [];
    for (const [taskId, taskObj] of cuState.pinnedTasks.entries()) {
      if (openTaskIds.has(taskId) && !isNonClickUpItemKey(taskId)) {
        pinnedTasks.push(taskObj);
      }
    }
    const pinnedGoogleEvents = [];
    for (const [itemKey, evObj] of googleState.calendar.pinnedEvents.entries()) {
      if (openTaskIds.has(itemKey)) {
        pinnedGoogleEvents.push(evObj);
      }
    }
    const pinnedGmailMessages = [];
    for (const [itemKey, msgObj] of googleState.gmail.pinnedMessages.entries()) {
      if (openTaskIds.has(itemKey)) {
        pinnedGmailMessages.push(msgObj);
      }
    }
    const pinnedGitHubBranches = [];
    for (const [itemKey, brObj] of ghState.pinnedBranches.entries()) {
      if (openTaskIds.has(itemKey)) {
        pinnedGitHubBranches.push(brObj);
      }
    }
    return {
      version: 2,
      nextNodeSeq,
      nextTabSeq,
      activeTabId: activeWorkspaceTabId,
      activeSideTab,
      sideZoneHidden: document.body.classList.contains('hide-side-zone'),
      focusedTermPaneId,
      termTree: serializeTermTree(termRootTree),
      tabs,
      hiddenTerms,
      pinnedTasks,
      pinnedGoogleEvents,
      pinnedGmailMessages,
      pinnedGitHubBranches
    };
  }

  function flushWorkspaceStateBeacon() {
    if (workspaceRestoring || workspaceStateFrozenForRestart || initCfg.cleanMode) return;
    clearTimeout(saveWsTimer);
    saveWsTimer = null;
    try {
      const body = JSON.stringify(buildWorkspaceStateSnapshot());
      if (navigator.sendBeacon) {
        navigator.sendBeacon('/api/workspace-state', body);
      } else {
        fetch('/api/workspace-state', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body,
          keepalive: true
        }).catch(() => {});
      }
    } catch {}
  }

  async function flushWorkspaceStateAsync(timeoutMs = 260) {
    if (workspaceRestoring || workspaceStateFrozenForRestart || initCfg.cleanMode) return;
    clearTimeout(saveWsTimer);
    saveWsTimer = null;
    try {
      const body = JSON.stringify(buildWorkspaceStateSnapshot());
      const req = fetch('/api/workspace-state', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body,
        keepalive: true
      }).catch(() => {});
      await Promise.race([req, new Promise((resolve) => setTimeout(resolve, timeoutMs))]);
    } catch {}
  }

  let nativeCloseFlushing = false;
  window.__mdvFlushBeforeNativeClose = async () => {
    if (nativeCloseFlushing) return;
    nativeCloseFlushing = true;
    try {
      const pendingSidLookups = [];
      for (const p of termPanes.values()) {
        if (
          (p.claudeActive || p.claudeState !== 'none') &&
          !p.resumedClaudeSessionId &&
          !p.dedicatedInstabox
        ) {
          pendingSidLookups.push(resolveClaudeSessionIdForPane(p));
        }
      }
      if (pendingSidLookups.length > 0) {
        await Promise.race([
          Promise.allSettled(pendingSidLookups),
          new Promise((r) => setTimeout(r, 260))
        ]);
      }
    } catch {}
    await flushWorkspaceStateAsync(220);
    workspaceStateFrozenForRestart = true;
    postNativeWin('force_close');
  };

  function scheduleSaveWorkspaceState() {
    if (workspaceRestoring || workspaceStateFrozenForRestart || initCfg.cleanMode) return;
    clearTimeout(saveWsTimer);
    saveWsTimer = setTimeout(() => {
      saveWsTimer = null;
      const body = JSON.stringify(buildWorkspaceStateSnapshot());
      fetch('/api/workspace-state', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body
      }).catch(() => {});
    }, 120);
  }

  window.addEventListener('pagehide', flushWorkspaceStateBeacon);
  window.addEventListener('beforeunload', flushWorkspaceStateBeacon);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden') {
      flushWorkspaceStateBeacon();
    }
  });

  function showToast(msg) {
    if (!vimToastEl) return;
    vimToastEl.textContent = msg;
    vimToastEl.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      vimToastEl.hidden = true;
    }, 1450);
  }

  function flashReloadIndicator() {
    if (!reloadPillEl) return;
    reloadPillEl.hidden = false;
    clearTimeout(reloadPillTimer);
    reloadPillTimer = setTimeout(() => {
      reloadPillEl.hidden = true;
    }, 1500);
  }

  // =========================================================================
  // SLEEK CUSTOM COMBOBOX COMPONENT (Portal Popover + Live Filter + Swatches)
  // =========================================================================
  const THEME_COMBO_META = {
    tokyo: { bg: '#161926', dot: '#7aa2f7', hint: 'Oscuro' },
    'github-dark': { bg: '#161b22', dot: '#58a6ff', hint: 'Oscuro' },
    catppuccin: { bg: '#1e1e2e', dot: '#cba6f7', hint: 'Pastel' },
    light: { bg: '#f8fafc', dot: '#2563eb', hint: 'Claro' }
  };

  const TERM_FONTS = {
    iosevka: {
      label: 'Iosevka Term',
      probes: ['MDV IosevkaTerm Nerd', 'IosevkaTerm Nerd Font', 'IosevkaTerm NF', 'Iosevka Term', 'Iosevka'],
      stack:
        '"MDV IosevkaTerm Nerd", "IosevkaTerm Nerd Font", "IosevkaTerm NF", "IosevkaTerm Nerd Font Mono", "IosevkaTerm NFM", "Iosevka Term", "Iosevka Nerd Font", "Iosevka NF", "Iosevka", "Cascadia Code", monospace'
    },
    jetbrains: {
      label: 'JetBrains Mono',
      probes: ['JetBrainsMono Nerd Font', 'JetBrainsMono NF', 'JetBrainsMono NFM', 'JetBrains Mono'],
      stack:
        '"JetBrainsMono Nerd Font", "JetBrainsMono NF", "JetBrainsMono Nerd Font Mono", "JetBrainsMono NFM", "JetBrains Mono", monospace'
    },
    cascadia: {
      label: 'Cascadia Code',
      probes: ['CaskaydiaCove Nerd Font', 'CaskaydiaCove NF', 'Cascadia Code NF', 'Cascadia Code', 'Cascadia Mono'],
      stack:
        '"CaskaydiaCove Nerd Font", "CaskaydiaCove NF", "CaskaydiaMono Nerd Font", "CaskaydiaMono NF", "Cascadia Code NF", "Cascadia Mono NF", "Cascadia Code", "Cascadia Mono", monospace'
    },
    fira: {
      label: 'Fira Code',
      probes: ['FiraCode Nerd Font', 'FiraCode NF', 'FiraCode NFM', 'Fira Code'],
      stack:
        '"FiraCode Nerd Font", "FiraCode NF", "FiraCode Nerd Font Mono", "FiraCode NFM", "Fira Code", monospace'
    },
    meslo: {
      label: 'MesloLGS NF',
      probes: ['MesloLGS Nerd Font', 'MesloLGS NF', 'MesloLGM NF', 'Meslo LG S'],
      stack:
        '"MesloLGS Nerd Font", "MesloLGS NF", "MesloLGM Nerd Font", "MesloLGM NF", "Meslo LG S", monospace'
    },
    hack: {
      label: 'Hack',
      probes: ['Hack Nerd Font', 'Hack NF', 'Hack NFM', 'Hack'],
      stack: '"Hack Nerd Font", "Hack NF", "Hack Nerd Font Mono", "Hack NFM", "Hack", monospace'
    },
    '0xproto': {
      label: '0xProto',
      probes: ['0xProto Nerd Font', '0xProto NF', '0xProto'],
      stack: '"0xProto Nerd Font", "0xProto NF", "0xProto", monospace'
    },
    geist: {
      label: 'Geist Mono',
      probes: ['GeistMono Nerd Font', 'GeistMono NF', 'Geist Mono'],
      stack: '"GeistMono Nerd Font", "GeistMono NF", "Geist Mono", monospace'
    },
    commit: {
      label: 'Commit Mono',
      probes: ['CommitMono Nerd Font', 'CommitMono NF', 'CommitMono', 'Commit Mono'],
      stack: '"CommitMono Nerd Font", "CommitMono NF", "CommitMono", "Commit Mono", monospace'
    },
    victor: {
      label: 'Victor Mono',
      probes: ['VictorMono Nerd Font', 'VictorMono NF', 'Victor Mono'],
      stack: '"VictorMono Nerd Font", "VictorMono NF", "Victor Mono", monospace'
    },
    ubuntu: {
      label: 'Ubuntu Mono',
      probes: ['UbuntuMono Nerd Font', 'UbuntuMono NF', 'Ubuntu Mono'],
      stack: '"UbuntuMono Nerd Font", "UbuntuMono NF", "Ubuntu Mono", monospace'
    },
    'source-code': {
      label: 'Source Code Pro',
      probes: ['SauceCodePro Nerd Font', 'SauceCodePro NF', 'Source Code Pro'],
      stack: '"SauceCodePro Nerd Font", "SauceCodePro NF", "Source Code Pro", monospace'
    },
    'ibm-plex': {
      label: 'IBM Plex Mono',
      probes: ['BlexMono Nerd Font', 'BlexMono NF', 'IBM Plex Mono'],
      stack: '"BlexMono Nerd Font", "BlexMono NF", "IBM Plex Mono", monospace'
    },
    consolas: {
      label: 'Consolas',
      probes: ['Consolas'],
      stack: '"Consolas", "Lucida Console", monospace'
    },
    monospace: {
      label: 'Sistema Mono',
      probes: [],
      stack: '"SF Mono", "Menlo", "Monaco", ui-monospace, monospace'
    }
  };

  const detectedFontAvailability = new Map();
  function isTermFontInstalled(fontKey) {
    if (fontKey === 'monospace') return true;
    if (detectedFontAvailability.has(fontKey)) return detectedFontAvailability.get(fontKey);
    const entry = TERM_FONTS[fontKey];
    if (!entry || !entry.probes?.length) return false;
    try {
      const c = document.createElement('canvas');
      const g = c.getContext('2d');
      if (!g) return false;
      const sample = 'mmmmmmmmmmlliWW01@#';
      g.font = '16px serif';
      const wSerif = g.measureText(sample).width;
      g.font = '16px sans-serif';
      const wSans = g.measureText(sample).width;
      for (const fam of entry.probes) {
        g.font = `16px "${fam}", serif`;
        const w1 = g.measureText(sample).width;
        g.font = `16px "${fam}", sans-serif`;
        const w2 = g.measureText(sample).width;
        if (Math.abs(w1 - wSerif) > 0.05 || Math.abs(w2 - wSans) > 0.05) {
          detectedFontAvailability.set(fontKey, true);
          return true;
        }
      }
    } catch {}
    detectedFontAvailability.set(fontKey, false);
    return false;
  }

  let currentTermFontKey =
    localStorage.getItem('mdv-term-font') || initCfg.defaultTermFont || 'iosevka';
  if (!TERM_FONTS[currentTermFontKey]) currentTermFontKey = 'iosevka';
  const loadedTermFontKeys = new Set();
  const pendingTermFontLoads = new Map();

  function notifyAllTerminalsFontMetricsDirty() {
    for (const tp of termPanes.values()) {
      tp.needsFontRefit = true;
      if (!isPaneEffectivelyHidden(tp)) {
        tp.fitTerminal?.(false, { repaint: true });
      }
    }
  }

  function ensureTerminalFontLoaded(fontKey, termPx) {
    if (!document.fonts?.load) return;
    if (loadedTermFontKeys.has(fontKey)) return;
    const activeProbes = TERM_FONTS[fontKey]?.probes || [];
    if (!activeProbes.length) {
      loadedTermFontKeys.add(fontKey);
      return;
    }
    if (pendingTermFontLoads.has(fontKey)) return;
    const p = Promise.allSettled(
      activeProbes.slice(0, 3).map((f) => document.fonts.load(`${termPx}px "${f}"`))
    )
      .then(() => {
        pendingTermFontLoads.delete(fontKey);
        loadedTermFontKeys.add(fontKey);
        if (currentTermFontKey === fontKey) {
          notifyAllTerminalsFontMetricsDirty();
        }
      })
      .catch(() => {
        pendingTermFontLoads.delete(fontKey);
      });
    pendingTermFontLoads.set(fontKey, p);
  }

  try {
    document.fonts?.ready?.then?.(() => {
      if (termPanes.size > 0) {
        notifyAllTerminalsFontMetricsDirty();
      }
    });
  } catch {}

  function resolveTermFontStack(key = currentTermFontKey) {
    return (TERM_FONTS[key] || TERM_FONTS.iosevka).stack;
  }

  const CU_AREA_META = {
    all: { color: '#94a3b8', shortLabel: 'Todas las áreas' },
    'Producto (Sietea y Sieteav2)': { color: '#ef4444', shortLabel: 'Sietea y Sieteav2' },
    'Producto (Dashboard y móvil)': { color: '#22c55e', shortLabel: 'Dashboard y móvil' },
    'Producto Interno': { color: '#8b5cf6', shortLabel: 'Producto Interno' },
    'Infraestructura y seguridad': { color: '#f97316', shortLabel: 'Infraestructura' },
    'Automatizaciones Operativas': { color: '#38bdf8', shortLabel: 'Automatizaciones Op.' },
    unclassified: { color: '#64748b', shortLabel: 'Sin área' }
  };

  let activeOpenCombobox = null;

  function createMdvCombobox(
    selectEl,
    { kind = 'default', filterPlaceholder = 'Filtrar opciones...', searchable = true, getDynamicHint = null } = {}
  ) {
    if (!selectEl) return null;
    selectEl.classList.add('mdv-native-select-hidden');

    const root = document.createElement('div');
    root.className = `mdv-combobox is-${kind}`;
    if (selectEl.hidden) root.hidden = true;

    const trigger = document.createElement('button');
    trigger.type = 'button';
    trigger.className = 'mdv-combobox-trigger';
    trigger.setAttribute('role', 'combobox');
    trigger.setAttribute('aria-haspopup', 'listbox');
    trigger.setAttribute('aria-expanded', 'false');
    if (selectEl.title) trigger.title = selectEl.title;
    if (selectEl.getAttribute('aria-label')) {
      trigger.setAttribute('aria-label', selectEl.getAttribute('aria-label'));
    }

    const leadSpan = document.createElement('span');
    leadSpan.className = 'mdv-combobox-lead';
    const labelSpan = document.createElement('span');
    labelSpan.className = 'mdv-combobox-label';
    const chevronWrap = document.createElement('span');
    chevronWrap.innerHTML = `<svg class="mdv-combobox-chevron" viewBox="0 0 16 16" width="12" height="12" fill="none"><path d="M4 6l4 4 4-4" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg>`;

    trigger.append(leadSpan, labelSpan, chevronWrap.firstElementChild);
    root.appendChild(trigger);
    selectEl.insertAdjacentElement('afterend', root);

    const popover = document.createElement('div');
    popover.className = 'mdv-combobox-popover';
    popover.hidden = true;
    popover.tabIndex = -1;
    popover.innerHTML = `
      <div class="mdv-combobox-search-wrap"${searchable ? '' : ' hidden'}>
        <svg class="mdv-combobox-search-icon" viewBox="0 0 16 16" width="12" height="12" fill="none"><circle cx="7" cy="7" r="4.8" stroke="currentColor" stroke-width="1.5"/><path d="M10.6 10.6L14 14" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>
        <input type="text" class="mdv-combobox-search" placeholder="${escapeHtmlAttr(filterPlaceholder)}" autocomplete="off" spellcheck="false" />
      </div>
      <ul class="mdv-combobox-list" role="listbox"></ul>`;
    document.body.appendChild(popover);

    const searchInput = popover.querySelector('.mdv-combobox-search');
    const listEl = popover.querySelector('.mdv-combobox-list');

    let isOpen = false;
    let highlightedIdx = 0;
    let filteredOptions = [];

    const buildLeadHtml = (val, text) => {
      if (kind === 'theme') {
        const meta = THEME_COMBO_META[val] || THEME_COMBO_META.tokyo;
        return `<span class="mdv-combobox-swatch" style="background:${meta.bg}"><span class="mdv-combobox-swatch-dot" style="background:${meta.dot}"></span></span>`;
      }
      if (kind === 'font') {
        return `<span class="mdv-combobox-font-icon">Aa</span>`;
      }
      if (kind === 'fontsize') {
        return `<span class="mdv-combobox-size-icon">T</span>`;
      }
      if (kind === 'uiscale') {
        return `<span class="mdv-combobox-uiscale-icon">UI</span>`;
      }
      if (kind === 'wsl') {
        return `<span class="mdv-combobox-wsl-icon">&gt;_</span>`;
      }
      if (kind === 'area') {
        const col = CU_AREA_META[val]?.color || '#64748b';
        return `<span class="mdv-combobox-area-dot" style="background:${col}"></span>`;
      }
      if (kind === 'groupby') {
        return `<span class="mdv-combobox-group-icon" aria-hidden="true"><svg viewBox="0 0 16 16" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round"><path d="M2.5 4h11M2.5 8h7.5M2.5 12h9.5"/></svg></span>`;
      }
      const ch = String(text || 'W').trim().charAt(0).toUpperCase() || 'W';
      return `<span class="mdv-combobox-ws-icon">${escapeHtmlAttr(ch)}</span>`;
    };

    const readSelectOptions = () =>
      Array.from(selectEl.options).map((opt) => {
        let hint = '';
        let previewFont = '';
        if (typeof getDynamicHint === 'function') {
          hint = getDynamicHint(opt.value) || '';
        } else if (kind === 'theme') {
          hint = THEME_COMBO_META[opt.value]?.hint || '';
        } else if (kind === 'font') {
          hint = isTermFontInstalled(opt.value) ? 'Instalada' : '';
          previewFont = TERM_FONTS[opt.value]?.stack || '';
        } else if (kind === 'fontsize' && opt.value === '11') {
          hint = 'Base';
        }
        return {
          value: opt.value,
          label: opt.textContent || opt.value,
          hint,
          previewFont
        };
      });

    const syncTrigger = () => {
      root.hidden = Boolean(selectEl.hidden);
      const opts = readSelectOptions();
      const current = opts.find((o) => o.value === selectEl.value) || opts[0];
      if (!current) {
        leadSpan.innerHTML = '';
        labelSpan.textContent = 'Sin opciones';
        return;
      }
      leadSpan.innerHTML = buildLeadHtml(current.value, current.label);
      labelSpan.textContent = current.label;
    };

    const positionPopover = () => {
      const rect = trigger.getBoundingClientRect();
      const minW =
        kind === 'fontsize'
          ? 128
          : kind === 'groupby'
            ? 180
            : kind === 'theme'
              ? 204
              : kind === 'font'
                ? 236
                : kind === 'area'
                  ? 256
                  : 228;
      const popWidth = Math.max(rect.width, minW);
      popover.style.width = `${Math.round(popWidth)}px`;

      let left = rect.left;
      if (left + popWidth > window.innerWidth - 8) {
        left = Math.max(8, rect.right - popWidth);
      }
      let top = rect.bottom + 6;
      const estHeight = Math.min(280, 44 + filteredOptions.length * 32);
      if (top + estHeight > window.innerHeight - 8 && rect.top > estHeight + 12) {
        top = rect.top - estHeight - 6;
      }
      popover.style.left = `${Math.round(left)}px`;
      popover.style.top = `${Math.round(top)}px`;
    };

    const renderList = () => {
      const q = (searchInput.value || '').trim().toLowerCase();
      const all = readSelectOptions();
      filteredOptions = q
        ? all.filter((o) => o.label.toLowerCase().includes(q) || o.hint.toLowerCase().includes(q))
        : all;

      if (!filteredOptions.length) {
        highlightedIdx = -1;
        listEl.innerHTML = `<li class="mdv-combobox-empty">Sin coincidencias</li>`;
        return;
      }

      if (highlightedIdx < 0 || highlightedIdx >= filteredOptions.length) {
        const selIdx = filteredOptions.findIndex((o) => o.value === selectEl.value);
        highlightedIdx = selIdx >= 0 ? selIdx : 0;
      }

      listEl.innerHTML = filteredOptions
        .map((opt, idx) => {
          const isSel = opt.value === selectEl.value;
          const isHi = idx === highlightedIdx;
          const fontStyle = opt.previewFont ? ` style="font-family:${escapeHtmlAttr(opt.previewFont)}"` : '';
          return `
            <li class="mdv-combobox-option${isSel ? ' is-selected' : ''}${isHi ? ' is-highlighted' : ''}" role="option" aria-selected="${isSel ? 'true' : 'false'}" data-combo-idx="${idx}" data-combo-val="${escapeHtmlAttr(opt.value)}">
              ${buildLeadHtml(opt.value, opt.label)}
              <span class="mdv-combobox-opt-text"${fontStyle}>${escapeHtmlAttr(opt.label)}</span>
              ${opt.hint ? `<span class="mdv-combobox-opt-hint">${escapeHtmlAttr(opt.hint)}</span>` : ''}
              <svg class="mdv-combobox-check" viewBox="0 0 16 16" fill="none"><path d="M3.2 8.4l3.1 3.1 6.5-6.8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>
            </li>`;
        })
        .join('');
    };

    const updateHighlightDom = () => {
      const items = listEl.querySelectorAll('.mdv-combobox-option');
      items.forEach((el, idx) => {
        const hi = idx === highlightedIdx;
        el.classList.toggle('is-highlighted', hi);
        if (hi) el.scrollIntoView({ block: 'nearest' });
      });
    };

    const close = ({ restoreTerminalFocus = true } = {}) => {
      if (!isOpen) return;
      isOpen = false;
      if (activeOpenCombobox === api) activeOpenCombobox = null;
      popover.hidden = true;
      root.classList.remove('is-open');
      trigger.setAttribute('aria-expanded', 'false');
      scheduleSyncNativeMiniBrowserBounds();
      if (restoreTerminalFocus && focusZone === 'terminal') {
        activeTermPane()?.term?.focus?.();
      }
    };

    const selectOptionAt = (idx) => {
      const chosen = filteredOptions[idx];
      if (!chosen) return;
      const changed = selectEl.value !== chosen.value;
      selectEl.value = chosen.value;
      syncTrigger();
      close({ restoreTerminalFocus: !isSettingsMenuOpen() });
      if (changed) {
        selectEl.dispatchEvent(new Event('change', { bubbles: true }));
      }
    };

    const open = () => {
      if (isOpen) {
        close();
        return;
      }
      if (activeOpenCombobox && activeOpenCombobox !== api) {
        activeOpenCombobox.close({ restoreTerminalFocus: false });
      }
      if (readSelectOptions().length === 0) return;
      isOpen = true;
      activeOpenCombobox = api;
      searchInput.value = '';
      highlightedIdx = -1;
      renderList();
      popover.hidden = false;
      root.classList.add('is-open');
      trigger.setAttribute('aria-expanded', 'true');
      positionPopover();
      scheduleSyncNativeMiniBrowserBounds();
      requestAnimationFrame(() => {
        updateHighlightDom();
        if (searchable) {
          searchInput.focus();
        } else {
          popover.focus();
        }
      });
    };

    trigger.addEventListener('click', (e) => {
      e.preventDefault();
      e.stopPropagation();
      open();
    });

    trigger.addEventListener('keydown', (e) => {
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Enter' || e.key === ' ') {
        e.preventDefault();
        open();
      }
    });

    searchInput.addEventListener('input', () => {
      highlightedIdx = 0;
      renderList();
    });

    const handleNavKey = (e) => {
      if (e.key === 'ArrowDown') {
        e.preventDefault();
        e.stopPropagation();
        if (filteredOptions.length) {
          highlightedIdx = (highlightedIdx + 1) % filteredOptions.length;
          updateHighlightDom();
        }
      } else if (e.key === 'ArrowUp') {
        e.preventDefault();
        e.stopPropagation();
        if (filteredOptions.length) {
          highlightedIdx = (highlightedIdx - 1 + filteredOptions.length) % filteredOptions.length;
          updateHighlightDom();
        }
      } else if (e.key === 'Enter') {
        e.preventDefault();
        e.stopPropagation();
        if (highlightedIdx >= 0) selectOptionAt(highlightedIdx);
      } else if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        close({ restoreTerminalFocus: !isSettingsMenuOpen() });
      }
    };

    searchInput.addEventListener('keydown', handleNavKey);
    popover.addEventListener('keydown', (e) => {
      if (e.target === searchInput) return;
      handleNavKey(e);
    });

    listEl.addEventListener('mousemove', (e) => {
      const optEl = e.target.closest('[data-combo-idx]');
      if (!optEl) return;
      const idx = Number(optEl.getAttribute('data-combo-idx'));
      if (Number.isFinite(idx) && idx !== highlightedIdx) {
        highlightedIdx = idx;
        updateHighlightDom();
      }
    });

    listEl.addEventListener('mousedown', (e) => {
      // Prevent blur before click registers
      e.preventDefault();
    });

    listEl.addEventListener('click', (e) => {
      const optEl = e.target.closest('[data-combo-idx]');
      if (!optEl) return;
      e.preventDefault();
      e.stopPropagation();
      selectOptionAt(Number(optEl.getAttribute('data-combo-idx')));
    });

    const api = {
      root,
      popover,
      open,
      close,
      positionPopover,
      syncFromSelect() {
        syncTrigger();
        if (isOpen) {
          renderList();
          positionPopover();
        }
      }
    };

    syncTrigger();
    return api;
  }

  function parseInstaboxUri(raw) {
    const s = String(raw || '').trim();
    if (!s.toLowerCase().startsWith('instabox://')) return null;
    const rest = s.slice('instabox://'.length);
    const slashIdx = rest.indexOf('/');
    if (slashIdx < 0) {
      return rest ? { boxName: rest, remotePath: '~' } : null;
    }
    const boxName = rest.slice(0, slashIdx).trim();
    if (!boxName) return null;
    const tail = rest.slice(slashIdx + 1).trim();
    let remotePath = '~';
    if (!tail || tail === '~') {
      remotePath = '~';
    } else if (tail.startsWith('~/')) {
      remotePath = tail;
    } else {
      remotePath = `/${tail}`;
    }
    return { boxName, remotePath };
  }

  function formatHomeDisplayPath(uriOrPath) {
    const ibx = parseInstaboxUri(uriOrPath);
    if (ibx) {
      return `${ibx.boxName}:${ibx.remotePath}`;
    }
    return String(uriOrPath || '');
  }

  let cachedInstaboxBoxes = null;
  const cachedBoxShortcuts = new Map();
  let expandedShortcutBox = initCfg.homeBoxName || '';

  if (termWslPopoverEl && termWslPopoverEl.parentElement !== document.body) {
    document.body.appendChild(termWslPopoverEl);
  }

  const wslState = {
    available: Boolean(
      initCfg.wsl?.available && Array.isArray(initCfg.wsl?.distros) && initCfg.wsl.distros.length > 0
    ),
    distros: Array.isArray(initCfg.wsl?.distros) ? initCfg.wsl.distros : [],
    selectedDistro: localStorage.getItem('mdv-wsl-distro') || initCfg.wsl?.selectedDistro || '',
    effectiveDistro: initCfg.wsl?.effectiveDistro || '',
    targetPaneId: null,
    anchorEl: null
  };

  function positionWslPopover(anchorOverride = null) {
    if (!termWslPopoverEl || termWslPopoverEl.hidden) return;
    const anchor = anchorOverride || wslState.anchorEl || btnTermWsl;
    if (!anchor || typeof anchor.getBoundingClientRect !== 'function') return;
    const rect = anchor.getBoundingClientRect();
    const popWidth = 292;
    const clampedLeft = Math.max(8, Math.min(window.innerWidth - popWidth - 8, Math.round(rect.left)));
    const topPx = Math.max(8, Math.round(rect.bottom + 6));
    termWslPopoverEl.style.left = `${clampedLeft}px`;
    termWslPopoverEl.style.top = `${topPx}px`;
  }

  function findInstalledWslDistro(name) {
    const q = String(name || '').trim().toLowerCase();
    if (!q) return null;
    return wslState.distros.find((d) => String(d.name || '').toLowerCase() === q) || null;
  }

  function resolveCurrentWslDistro() {
    const fromSel = findInstalledWslDistro(wslState.selectedDistro);
    if (fromSel) return fromSel.name;
    const fromEff = findInstalledWslDistro(wslState.effectiveDistro);
    if (fromEff) return fromEff.name;
    const def = wslState.distros.find((d) => d.isDefault) || wslState.distros[0] || null;
    return def ? def.name : '';
  }

  function getTerminalPaneTypeKey(pane) {
    if (!pane) return '';
    if (pane.instabox) {
      return `ibx:${String(pane.instabox).trim().toLowerCase()}`;
    }
    const distro = String(pane.wslDistro || '').trim().toLowerCase();
    if (distro && wslState.available) {
      return `wsl:${distro}`;
    }
    return 'local';
  }

  function hasMultipleOpenTerminalTypes() {
    if (termPanes.size <= 1) return false;
    const types = new Set();
    for (const p of termPanes.values()) {
      const k = getTerminalPaneTypeKey(p);
      if (k) types.add(k);
      if (types.size > 1) return true;
    }
    return false;
  }

  function syncWslTopbarLabel() {
    const multiTypes = hasMultipleOpenTerminalTypes();
    if (termWslLabelEl) {
      const focused = focusedTermPaneId ? termPanes.get(focusedTermPaneId) : null;
      const paneDistro =
        focused && !focused.isHidden && !focused.dedicatedInstabox && focused.wslDistro
          ? focused.wslDistro
          : '';
      const label = paneDistro || resolveCurrentWslDistro() || 'WSL';
      termWslLabelEl.textContent = label;
      termWslLabelEl.hidden = !multiTypes;
      if (btnTermWsl) {
        btnTermWsl.title = `Instancia WSL activa: ${label} — clic para cambiar`;
      }
    }
    for (const p of termPanes.values()) {
      if (p.wslBadgeEl) {
        p.wslBadgeEl.hidden = Boolean(
          !multiTypes || p.instabox || !p.wslDistro || !wslState.available
        );
      }
    }
  }

  function syncWslControlsUi() {
    wslState.available = wslState.distros.length > 0;
    const eff = resolveCurrentWslDistro();
    wslState.effectiveDistro = eff;

    if (termWslWrapEl) {
      termWslWrapEl.hidden = !wslState.available;
    }
    if (wslSettingsRowEl) {
      wslSettingsRowEl.hidden = !wslState.available;
    }
    if (wslSelect) {
      const currentValues = Array.from(wslSelect.options).map((o) => o.value).join('\n');
      const nextValues = wslState.distros.map((d) => d.name).join('\n');
      if (currentValues !== nextValues) {
        wslSelect.innerHTML = wslState.distros
          .map((d) => `<option value="${escapeHtmlAttr(d.name)}">${escapeHtmlText(d.name)}</option>`)
          .join('');
      }
      if (eff) {
        wslSelect.value = eff;
      }
    }
    wslCombobox?.syncFromSelect();
    syncWslTopbarLabel();
  }

  async function fetchWslDistros(forceRefresh = false) {
    if (!forceRefresh && wslState.distros.length > 0) {
      return wslState;
    }
    try {
      const qs = forceRefresh ? '?refresh=1' : '';
      const res = await fetch(`/api/wsl/distros${qs}`, { cache: 'no-store' });
      if (res.ok) {
        const data = await res.json();
        if (Array.isArray(data?.distros)) {
          wslState.distros = data.distros;
          wslState.available = Boolean(data.available && data.distros.length > 0);
          if (!wslState.selectedDistro && data.selectedDistro) {
            wslState.selectedDistro = data.selectedDistro;
          }
          if (data.effectiveDistro) {
            wslState.effectiveDistro = data.effectiveDistro;
          }
          syncWslControlsUi();
        }
      }
    } catch {}
    return wslState;
  }

  function defaultLocalTermPrefix() {
    return wslState.available || initCfg.platform === 'windows' ? 'WSL' : 'Terminal';
  }

  function isSettingsMenuOpen() {
    return Boolean(settingsPopoverEl && !settingsPopoverEl.hidden);
  }

  function isHomeMenuOpen() {
    return Boolean(homePopoverEl && !homePopoverEl.hidden);
  }

  function isWslMenuOpen() {
    return Boolean(termWslPopoverEl && !termWslPopoverEl.hidden);
  }

  function isIbxMenuOpen() {
    return Boolean(termIbxPopoverEl && !termIbxPopoverEl.hidden);
  }

  function isTermMoreMenuOpen() {
    return Boolean(termMorePopoverEl && !termMorePopoverEl.hidden);
  }

  function closeTermMoreMenu({ restoreTerminalFocus = false } = {}) {
    if (!termMorePopoverEl || termMorePopoverEl.hidden) return;
    termMorePopoverEl.hidden = true;
    termMoreWrapEl?.classList.remove('is-open');
    btnTermMore?.setAttribute('aria-expanded', 'false');
    if (restoreTerminalFocus && focusZone === 'terminal') {
      activeTermPane()?.term?.focus?.();
    }
  }

  function toggleTermMoreMenu() {
    if (!termMorePopoverEl) return;
    if (!termMorePopoverEl.hidden) {
      closeTermMoreMenu({ restoreTerminalFocus: true });
      return;
    }
    closeSettingsMenu({ restoreTerminalFocus: false });
    closeHomeMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    if (activeOpenCombobox) activeOpenCombobox.close({ restoreTerminalFocus: false });
    syncTerminalZoomUi();
    termMorePopoverEl.hidden = false;
    termMoreWrapEl?.classList.add('is-open');
    btnTermMore?.setAttribute('aria-expanded', 'true');
  }

  function closeHomeMenu({ restoreTerminalFocus = false } = {}) {
    if (!homePopoverEl || homePopoverEl.hidden) return;
    homePopoverEl.hidden = true;
    homeWrapEl?.classList.remove('is-open');
    btnHome?.setAttribute('aria-expanded', 'false');
    if (restoreTerminalFocus && focusZone === 'terminal') {
      activeTermPane()?.term?.focus?.();
    }
  }

  function closeWslMenu({ restoreTerminalFocus = false } = {}) {
    if (!termWslPopoverEl || termWslPopoverEl.hidden) return;
    termWslPopoverEl.hidden = true;
    termWslWrapEl?.classList.remove('is-open');
    btnTermWsl?.setAttribute('aria-expanded', 'false');
    wslState.targetPaneId = null;
    wslState.anchorEl = null;
    if (restoreTerminalFocus && focusZone === 'terminal') {
      activeTermPane()?.term?.focus?.();
    }
  }

  function closeIbxMenu({ restoreTerminalFocus = false } = {}) {
    if (!termIbxPopoverEl || termIbxPopoverEl.hidden) return;
    termIbxPopoverEl.hidden = true;
    termIbxWrapEl?.classList.remove('is-open');
    btnTermInstabox?.setAttribute('aria-expanded', 'false');
    if (restoreTerminalFocus && focusZone === 'terminal') {
      activeTermPane()?.term?.focus?.();
    }
  }

  function closeSettingsMenu({ restoreTerminalFocus = false } = {}) {
    if (!settingsPopoverEl || settingsPopoverEl.hidden) return;
    if (
      activeOpenCombobox &&
      (activeOpenCombobox === wslCombobox ||
        activeOpenCombobox === uiScaleCombobox ||
        activeOpenCombobox === fontPtCombobox ||
        activeOpenCombobox === termFontCombobox ||
        activeOpenCombobox === themeCombobox)
    ) {
      activeOpenCombobox.close({ restoreTerminalFocus: false });
    }
    settingsPopoverEl.hidden = true;
    settingsWrapEl?.classList.remove('is-open');
    btnSettings?.setAttribute('aria-expanded', 'false');
    if (restoreTerminalFocus && focusZone === 'terminal') {
      activeTermPane()?.term?.focus?.();
    }
  }

  function toggleSettingsMenu() {
    if (!settingsPopoverEl) return;
    if (!settingsPopoverEl.hidden) {
      closeSettingsMenu({ restoreTerminalFocus: true });
      return;
    }
    closeHomeMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    if (activeOpenCombobox) {
      activeOpenCombobox.close({ restoreTerminalFocus: false });
    }
    settingsPopoverEl.hidden = false;
    settingsWrapEl?.classList.add('is-open');
    btnSettings?.setAttribute('aria-expanded', 'true');
  }

  async function renderWslTermPopover({ forceRefresh = false } = {}) {
    if (!termWslPopoverEl) return;
    if (forceRefresh || !wslState.distros.length) {
      termWslPopoverEl.innerHTML = `<div class="mdv-pop-loading">Detectando instancias de WSL...</div>`;
    }
    await fetchWslDistros(forceRefresh);
    if (!isWslMenuOpen()) return;

    const targetPane =
      (wslState.targetPaneId && termPanes.get(wslState.targetPaneId)) || activeTermPane();
    const activeDistro =
      (targetPane && !targetPane.dedicatedInstabox && targetPane.wslDistro) ||
      resolveCurrentWslDistro();

    if (!wslState.distros.length) {
      termWslPopoverEl.innerHTML = `
        <div class="mdv-pop-head">
          <span>Instancias de WSL</span>
          <button type="button" class="mdv-mini-btn" data-wsl-term-refresh title="Volver a detectar WSL">↻</button>
        </div>
        <div class="mdv-pop-empty">No se detectaron distribuciones WSL instaladas.</div>`;
      return;
    }

    // Proactively prewarm installed WSL distros as soon as the menu opens so switching or splitting is instant!
    const prewarmBaseCwd =
      (targetPane && !targetPane.dedicatedInstabox && !parseInstaboxUri(targetPane.liveCwd) && targetPane.liveCwd) ||
      resolvePreferredCwd() ||
      '';
    for (const d of wslState.distros.slice(0, 3)) {
      if (d?.name) {
        requestPtyPrewarm({ cwd: prewarmBaseCwd, wslDistro: d.name });
      }
    }

    const rowsHtml = wslState.distros
      .map((d) => {
        const isCurrent =
          Boolean(activeDistro) && d.name.toLowerCase() === activeDistro.toLowerCase();
        const subParts = [`WSL ${d.version || 2}`];
        if (d.isDefault) subParts.push('Default en Windows');
        return `
          <div class="mdv-wsl-pop-row${isCurrent ? ' is-current' : ''}">
            <button type="button" class="mdv-pop-item mdv-wsl-main-btn${isCurrent ? ' is-current' : ''}" data-select-wsl-distro="${escapeHtmlAttr(d.name)}" title="Usar ${escapeHtmlAttr(d.name)} en la terminal activa y como predeterminada">
              <span class="mdv-ibx-dot ${isCurrent ? 'is-running' : ''}"></span>
              <span class="mdv-pop-item-main">
                <strong>${escapeHtmlText(d.name)}</strong>
                <small>${escapeHtmlText(subParts.join(' · '))}</small>
              </span>
              ${isCurrent ? '<span class="mdv-home-pill is-active">Actual</span>' : ''}
            </button>
            <button type="button" class="mdv-mini-btn mdv-wsl-split-btn" data-split-wsl-distro="${escapeHtmlAttr(d.name)}" title="Abrir nueva terminal dividida en ${escapeHtmlAttr(d.name)}">+|</button>
          </div>`;
      })
      .join('');

    termWslPopoverEl.innerHTML = `
      <div class="mdv-pop-head">
        <span>Instancia de WSL (Terminal)</span>
        <button type="button" class="mdv-mini-btn" data-wsl-term-refresh title="Actualizar instancias instaladas">↻</button>
      </div>
      <div class="mdv-pop-list">${rowsHtml}</div>`;
  }

  function toggleWslMenu(targetPaneId = null, anchorEl = null) {
    if (!termWslPopoverEl) return;
    const nextAnchor = anchorEl || btnTermWsl;
    if (
      !termWslPopoverEl.hidden &&
      (!targetPaneId || wslState.targetPaneId === targetPaneId) &&
      (!anchorEl || wslState.anchorEl === anchorEl)
    ) {
      closeWslMenu({ restoreTerminalFocus: true });
      return;
    }
    closeSettingsMenu({ restoreTerminalFocus: false });
    closeHomeMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    if (activeOpenCombobox) activeOpenCombobox.close({ restoreTerminalFocus: false });
    wslState.targetPaneId = targetPaneId || focusedTermPaneId || null;
    wslState.anchorEl = nextAnchor;
    termWslPopoverEl.hidden = false;
    positionWslPopover(nextAnchor);
    if (!anchorEl || anchorEl === btnTermWsl) {
      termWslWrapEl?.classList.add('is-open');
      btnTermWsl?.setAttribute('aria-expanded', 'true');
    }
    renderWslTermPopover({ forceRefresh: false });
  }

  async function selectWslDistro(
    distroName,
    { targetPaneId = null, switchActivePane = true } = {}
  ) {
    const matched = findInstalledWslDistro(distroName);
    const chosen = matched ? matched.name : String(distroName || '').trim();
    if (!chosen) return;

    const resolvedTargetId = targetPaneId || wslState.targetPaneId || focusedTermPaneId;
    closeWslMenu({ restoreTerminalFocus: false });

    wslState.selectedDistro = chosen;
    wslState.effectiveDistro = chosen;
    localStorage.setItem('mdv-wsl-distro', chosen);
    savePrefs({ wsl_distro: chosen });

    const pane = (resolvedTargetId && termPanes.get(resolvedTargetId)) || activeTermPane();
    if (switchActivePane && pane) {
      if (pane.dedicatedInstabox) {
        splitTerminalPane(pane.id, null, '', { wslDistro: chosen });
      } else if (String(pane.wslDistro || '').toLowerCase() !== chosen.toLowerCase()) {
        await pane.switchWslDistro?.(chosen);
      } else {
        pane.term?.focus?.();
      }
    }
    syncWslControlsUi();
    scheduleSaveWorkspaceState();
    showToast(`WSL: ${chosen}`);
  }

  async function fetchInstaboxBoxes(forceRefresh = false) {
    if (!forceRefresh && cachedInstaboxBoxes) {
      return cachedInstaboxBoxes;
    }
    try {
      const qs = forceRefresh ? '?refresh=1' : '';
      const res = await fetch(`/api/instabox/boxes${qs}`, { cache: 'no-store' });
      if (res.ok) {
        cachedInstaboxBoxes = await res.json();
        return cachedInstaboxBoxes;
      }
    } catch {}
    return cachedInstaboxBoxes || { available: false, boxes: [], error: 'No se pudo consultar instabox ls' };
  }

  async function fetchShortcutsForBox(boxName, forceRefresh = false) {
    if (!forceRefresh && cachedBoxShortcuts.has(boxName)) {
      return cachedBoxShortcuts.get(boxName);
    }
    try {
      const res = await fetch(`/api/instabox/shortcuts?box=${encodeURIComponent(boxName)}`, {
        cache: 'no-store'
      });
      const data = await res.json().catch(() => ({}));
      if (res.ok && data?.ok && Array.isArray(data.shortcuts)) {
        cachedBoxShortcuts.set(boxName, { ok: true, shortcuts: data.shortcuts });
        return cachedBoxShortcuts.get(boxName);
      }
      return { ok: false, error: data?.error || 'No se pudo conectar a la sandbox' };
    } catch {
      return { ok: false, error: 'Error de red conectando a la sandbox' };
    }
  }

  function statusDotClass(status) {
    const s = String(status || '').toLowerCase();
    if (s === 'running' || s === 'started') return 'is-running';
    if (s === 'paused' || s === 'suspended' || s === 'waking' || s === 'starting') return 'is-paused';
    return 'is-stopped';
  }

  async function renderIbxTermPopover({ forceRefresh = false } = {}) {
    if (!termIbxPopoverEl) return;
    if (!cachedInstaboxBoxes || forceRefresh) {
      termIbxPopoverEl.innerHTML = `<div class="mdv-pop-loading">Consultando <code>instabox ls</code>...</div>`;
    }
    const info = await fetchInstaboxBoxes(forceRefresh);
    if (!isIbxMenuOpen()) return;

    if (!info.available) {
      termIbxPopoverEl.innerHTML = `
        <div class="mdv-pop-head">
          <span>Terminales Instabox</span>
          <button type="button" class="mdv-mini-btn" data-ibx-term-refresh title="Reintentar">↻</button>
        </div>
        <div class="mdv-pop-empty">${escapeHtmlAttr(info.error || 'CLI instabox no disponible')}</div>`;
      return;
    }

    const boxes = Array.isArray(info.boxes) ? info.boxes : [];
    const listHtml = boxes.length
      ? boxes
          .map(
            (b) => `
          <button type="button" class="mdv-pop-item" data-open-ibx-term="${escapeHtmlAttr(b.name)}" title="Abrir nueva terminal con instabox ssh ${escapeHtmlAttr(b.name)}">
            <span class="mdv-ibx-dot ${statusDotClass(b.status)}"></span>
            <span class="mdv-pop-item-main">
              <strong>${escapeHtmlAttr(b.name)}</strong>
              <small>${escapeHtmlAttr(b.status)}${b.template ? ` · ${escapeHtmlAttr(b.template)}` : ''}</small>
            </span>
            <span class="mdv-kbd">ssh</span>
          </button>`
          )
          .join('')
      : `<div class="mdv-pop-empty">${escapeHtmlAttr(info.error || 'No tienes sandboxes creadas en Instabox.')}</div>`;

    termIbxPopoverEl.innerHTML = `
      <div class="mdv-pop-head">
        <span>Nueva terminal en Instabox</span>
        <button type="button" class="mdv-mini-btn" data-ibx-term-refresh title="Actualizar sandboxes">↻</button>
      </div>
      <div class="mdv-pop-list">${listHtml}</div>`;
  }

  function toggleIbxMenu() {
    if (!termIbxPopoverEl) return;
    if (!termIbxPopoverEl.hidden) {
      closeIbxMenu({ restoreTerminalFocus: true });
      return;
    }
    closeSettingsMenu({ restoreTerminalFocus: false });
    closeHomeMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    if (activeOpenCombobox) activeOpenCombobox.close({ restoreTerminalFocus: false });
    termIbxPopoverEl.hidden = false;
    termIbxWrapEl?.classList.add('is-open');
    btnTermInstabox?.setAttribute('aria-expanded', 'true');
    renderIbxTermPopover({ forceRefresh: false });
  }

  async function renderHomePopover({ forceRefresh = false } = {}) {
    if (!homePopoverEl) return;
    const curNorm = normalizeComparablePath(initCfg.workspaceDir);

    let homesData = null;
    try {
      const hRes = await fetch('/api/homes', { cache: 'no-store' });
      if (hRes.ok) homesData = await hRes.json();
    } catch {}

    const quickEntries = [];
    const seenNorm = new Set();
    const pushQuick = (uri, label, isRemote, badgeText = '') => {
      if (!uri) return;
      const norm = normalizeComparablePath(uri);
      if (!norm || seenNorm.has(norm)) return;
      seenNorm.add(norm);
      quickEntries.push({
        uri,
        label: label || uri.split(/[/\\]/).filter(Boolean).pop() || uri,
        isRemote: Boolean(isRemote || parseInstaboxUri(uri)),
        isCurrent: norm === curNorm,
        badgeText
      });
    };

    if (homesData?.launchHome?.uri) {
      pushQuick(homesData.launchHome.uri, homesData.launchHome.label, false, 'Local inicial');
    } else if (initCfg.localLaunchDir) {
      pushQuick(initCfg.localLaunchDir, '', false, 'Local inicial');
    }
    if (Array.isArray(homesData?.terminalHomes)) {
      for (const th of homesData.terminalHomes) {
        pushQuick(th.uri, th.label, th.isRemote, 'En terminal');
      }
    }
    const recents = Array.isArray(homesData?.recentHomes)
      ? homesData.recentHomes
      : Array.isArray(initCfg.recentHomes)
        ? initCfg.recentHomes
        : [];
    for (const rh of recents) {
      pushQuick(rh.uri, rh.label, rh.isRemote, '');
    }

    const quickHtml = quickEntries
      .slice(0, 8)
      .map(
        (item) => `
        <button type="button" class="mdv-pop-item${item.isCurrent ? ' is-current' : ''}" data-select-home="${escapeHtmlAttr(item.uri)}" title="${escapeHtmlAttr(formatHomeDisplayPath(item.uri))}">
          <span class="mdv-home-item-icon">${item.isRemote ? '☁' : '💻'}</span>
          <span class="mdv-pop-item-main">
            <strong>${escapeHtmlAttr(item.label)}</strong>
            <small>${escapeHtmlAttr(formatHomeDisplayPath(item.uri))}</small>
          </span>
          ${item.isCurrent ? '<span class="mdv-home-pill is-active">Actual</span>' : item.badgeText ? `<span class="mdv-home-pill">${escapeHtmlAttr(item.badgeText)}</span>` : ''}
        </button>`
      )
      .join('');

    const ibxInfo = await fetchInstaboxBoxes(forceRefresh);
    if (!isHomeMenuOpen()) return;

    const boxes = Array.isArray(ibxInfo?.boxes) ? ibxInfo.boxes : [];
    if (!expandedShortcutBox && boxes.length > 0) {
      const preferred = boxes.find((b) => b.name === initCfg.homeBoxName) || boxes[0];
      expandedShortcutBox = preferred ? preferred.name : '';
    }

    let expandedShortcuts = null;
    if (expandedShortcutBox && boxes.some((b) => b.name === expandedShortcutBox)) {
      expandedShortcuts = await fetchShortcutsForBox(expandedShortcutBox, forceRefresh);
      if (!isHomeMenuOpen()) return;
    }

    const boxesHtml = !ibxInfo?.available
      ? `<div class="mdv-pop-empty">${escapeHtmlAttr(ibxInfo?.error || 'Instabox CLI no detectado')}</div>`
      : boxes.length === 0
        ? `<div class="mdv-pop-empty">${escapeHtmlAttr(ibxInfo?.error || 'Sin sandboxes activas')}</div>`
        : boxes
            .map((b) => {
              const isExp = b.name === expandedShortcutBox;
              let subHtml = '';
              if (isExp && expandedShortcuts) {
                if (!expandedShortcuts.ok) {
                  subHtml = `<div class="mdv-ibx-shortcuts-err">${escapeHtmlAttr(expandedShortcuts.error)}</div>`;
                } else {
                  const chips = (expandedShortcuts.shortcuts || [])
                    .map((sc) => {
                      const icon =
                        sc.kind === 'brain' || sc.kind === 'brain-session'
                          ? '🧠'
                          : sc.kind === 'repo'
                            ? '📦'
                            : '📁';
                      const isAct = normalizeComparablePath(sc.uri) === curNorm;
                      return `<button type="button" class="mdv-ibx-chip${isAct ? ' is-current' : ''}" data-select-home="${escapeHtmlAttr(sc.uri)}" title="${escapeHtmlAttr(sc.path)}">${icon} ${escapeHtmlAttr(sc.label)}</button>`;
                    })
                    .join('');
                  subHtml = `<div class="mdv-ibx-shortcuts">${chips}</div>`;
                }
              }
              return `
                <div class="mdv-ibx-box-card${isExp ? ' is-expanded' : ''}">
                  <div class="mdv-ibx-box-row">
                    <button type="button" class="mdv-ibx-box-toggle" data-expand-ibx-home="${escapeHtmlAttr(b.name)}" title="Explorar rutas rápidas en ${escapeHtmlAttr(b.name)}">
                      <span class="mdv-ibx-dot ${statusDotClass(b.status)}"></span>
                      <strong>${escapeHtmlAttr(b.name)}</strong>
                      <small>${escapeHtmlAttr(b.status)}</small>
                    </button>
                    <button type="button" class="mdv-mini-btn" data-select-home="instabox://${escapeHtmlAttr(b.name)}/~" title="Usar Home (~) de ${escapeHtmlAttr(b.name)}">🏠 Home</button>
                    <button type="button" class="mdv-mini-btn" data-open-ibx-term="${escapeHtmlAttr(b.name)}" title="Abrir terminal SSH en ${escapeHtmlAttr(b.name)}">&gt;_</button>
                  </div>
                  ${subHtml}
                </div>`;
            })
            .join('');

    homePopoverEl.innerHTML = `
      <div class="mdv-pop-head">
        <span>Home de Markdown (Local / Instabox)</span>
        <div class="mdv-pop-head-actions">
          ${isMacPlatform ? '<kbd class="mdv-kbd">⌘L</kbd>' : ''}
          <button type="button" class="mdv-mini-btn" data-home-pop-refresh title="Actualizar sandboxes y rutas">↻</button>
        </div>
      </div>
      <div class="mdv-pop-section-label">Accesos y terminales activas</div>
      <div class="mdv-pop-list">${quickHtml || '<div class="mdv-pop-empty">Sin rutas recientes</div>'}</div>
      <div class="mdv-pop-section-label">Sandboxes Instabox (Repos y Artifacts)</div>
      <div class="mdv-pop-ibx-list">${boxesHtml}</div>
      <form class="mdv-home-manual-form" data-home-manual-form>
        <input type="text" class="mdv-home-manual-input" placeholder="Ruta local o instabox://box/ruta..." value="${escapeHtmlAttr(initCfg.workspaceDir || '')}" spellcheck="false" autocomplete="off" />
        <button type="submit" class="mdv-pane-btn">Ir</button>
      </form>`;
  }

  function toggleHomeMenu() {
    if (!homePopoverEl) return;
    if (!homePopoverEl.hidden) {
      closeHomeMenu({ restoreTerminalFocus: true });
      return;
    }
    closeSettingsMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    if (activeOpenCombobox) activeOpenCombobox.close({ restoreTerminalFocus: false });
    homePopoverEl.hidden = false;
    homeWrapEl?.classList.add('is-open');
    btnHome?.setAttribute('aria-expanded', 'true');
    homePopoverEl.innerHTML = `<div class="mdv-pop-loading">Cargando ubicaciones...</div>`;
    renderHomePopover({ forceRefresh: false });
  }

  document.addEventListener('mousedown', (e) => {
    if (activeOpenCombobox) {
      if (
        !e.target.closest('.mdv-combobox-popover') &&
        !activeOpenCombobox.root.contains(e.target)
      ) {
        activeOpenCombobox.close({ restoreTerminalFocus: false });
      }
    }
    if (isSettingsMenuOpen()) {
      if (
        !settingsWrapEl?.contains(e.target) &&
        !e.target.closest('.mdv-combobox-popover')
      ) {
        closeSettingsMenu({ restoreTerminalFocus: false });
      }
    }
    if (isHomeMenuOpen() && !homeWrapEl?.contains(e.target)) {
      closeHomeMenu({ restoreTerminalFocus: false });
    }
    if (
      isWslMenuOpen() &&
      !termWslPopoverEl?.contains(e.target) &&
      !termWslWrapEl?.contains(e.target) &&
      !e.target.closest('[data-pane-wsl-badge]')
    ) {
      closeWslMenu({ restoreTerminalFocus: false });
    }
    if (isIbxMenuOpen() && !termIbxWrapEl?.contains(e.target)) {
      closeIbxMenu({ restoreTerminalFocus: false });
    }
    if (isTermMoreMenuOpen() && !termMoreWrapEl?.contains(e.target)) {
      closeTermMoreMenu({ restoreTerminalFocus: false });
    }
  });

  // =========================================================================
  // INTERACTIVE TERMINAL LINK BROWSER PICKER + MULTI-LINE URL LINK PROVIDER
  // =========================================================================
  let cachedInstalledBrowsers = null;
  let browserPickerBackdropEl = null;
  const bpState = {
    open: false,
    url: '',
    browsers: [],
    selectedIndex: 0,
    launching: false,
    lastOpenedAt: 0,
    lastOpenedUrl: ''
  };

  function isBrowserPickerOpen() {
    return bpState.open && Boolean(browserPickerBackdropEl) && !browserPickerBackdropEl.hidden;
  }

  function renderBrowserBrandSvg(kind) {
    switch (kind) {
      case 'chrome':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="9.5" stroke="#4285F4" stroke-width="2"/><path d="M12 7.5h8.2M8.1 14.2 4 7.1M15.9 14.2l-4.1 7.1" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" opacity="0.85"/><circle cx="12" cy="12" r="4" fill="#4285F4"/></svg>`;
      case 'brave':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><path d="M6.5 3.5h11l2.5 4.2-2.2 9.1L12 21l-5.8-4.2L4 7.7 6.5 3.5Z" stroke="#FB542B" stroke-width="1.8" stroke-linejoin="round"/><path d="M9 9.5h6l-1.2 4.3L12 15.5l-1.8-1.7L9 9.5Z" fill="#FB542B"/></svg>`;
      case 'firefox':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12.5" r="8.8" stroke="#FF7139" stroke-width="1.9"/><path d="M16.8 6.8c-2.6-.7-5.8.4-6.8 3.2-.8 2.3.5 5 3.1 5.4 2.1.3 4.1-1.1 4.4-3.2" stroke="#FFB703" stroke-width="1.9" stroke-linecap="round"/></svg>`;
      case 'edge':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><path d="M4.2 14.5C3.6 9.2 7.6 4.2 13 4.2c4.3 0 7.5 3 7.5 6.5 0 2.8-2.1 4.6-4.8 4.6-2.2 0-3.7-1.2-3.7-2.8 0-1.4 1.1-2.5 2.7-2.5" stroke="#0EA5E9" stroke-width="2" stroke-linecap="round"/><path d="M5.5 16.8c1.9 2.3 4.8 3.4 8.2 3.1 2.4-.2 4.5-1.1 5.8-2.3" stroke="#10B981" stroke-width="2" stroke-linecap="round"/></svg>`;
      case 'zen':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="9" stroke="#F472B6" stroke-width="1.9"/><circle cx="12" cy="12" r="4.8" stroke="#F472B6" stroke-width="1.7" opacity="0.85"/><circle cx="12" cy="12" r="1.6" fill="#F472B6"/></svg>`;
      case 'arc':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><path d="M4.5 18.5C4.5 10.5 7.8 5 12 5s7.5 5.5 7.5 13.5" stroke="#A78BFA" stroke-width="2.1" stroke-linecap="round"/><path d="M8.2 18.5c0-4.8 1.7-8.2 3.8-8.2s3.8 3.4 3.8 8.2" stroke="#60A5FA" stroke-width="1.8" stroke-linecap="round"/></svg>`;
      case 'vivaldi':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><rect x="3.2" y="3.2" width="17.6" height="17.6" rx="5" stroke="#EF3939" stroke-width="1.9"/><path d="M7.5 8l4.3 8.2L16.5 8" stroke="#EF3939" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
      case 'opera':
      case 'opera-gx':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="9" stroke="#FF1B2D" stroke-width="2"/><ellipse cx="12.5" cy="12" rx="4.2" ry="6.6" stroke="#FF1B2D" stroke-width="1.8"/></svg>`;
      case 'safari':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="9.2" stroke="#38BDF8" stroke-width="1.9"/><polygon points="16.4,7.6 13.5,13.5 7.6,16.4 10.5,10.5" fill="#38BDF8"/></svg>`;
      case 'chromium':
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="9.2" stroke="#60A5FA" stroke-width="1.9"/><circle cx="12" cy="12" r="3.8" fill="#60A5FA"/></svg>`;
      default:
        return `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" aria-hidden="true"><circle cx="12" cy="12" r="9" stroke="currentColor" stroke-width="1.8"/><path d="M3.5 12h17M12 3c2.5 2.6 3.8 5.6 3.8 9s-1.3 6.4-3.8 9c-2.5-2.6-3.8-5.6-3.8-9S9.5 5.6 12 3Z" stroke="currentColor" stroke-width="1.5"/></svg>`;
    }
  }

  async function fetchInstalledBrowsers(forceRefresh = false) {
    if (!forceRefresh && Array.isArray(cachedInstalledBrowsers) && cachedInstalledBrowsers.length > 0) {
      return cachedInstalledBrowsers;
    }
    try {
      const qs = forceRefresh ? '?refresh=1' : '';
      const res = await fetch(`/api/browsers${qs}`, { cache: 'no-store' });
      if (res.ok) {
        const data = await res.json();
        if (Array.isArray(data?.browsers) && data.browsers.length > 0) {
          cachedInstalledBrowsers = data.browsers;
          return cachedInstalledBrowsers;
        }
      }
    } catch {}
    return (
      cachedInstalledBrowsers || [
        {
          id: 'system-default',
          name: 'Navegador predeterminado del sistema',
          kind: 'default',
          supportsPrivate: false,
          isDefaultFallback: true
        }
      ]
    );
  }

  function ensureBrowserPickerDom() {
    if (browserPickerBackdropEl) return browserPickerBackdropEl;
    const backdrop = document.createElement('div');
    backdrop.id = 'mdv-browser-picker';
    backdrop.className = 'mdv-bp-backdrop';
    backdrop.hidden = true;
    backdrop.innerHTML = `
      <div class="mdv-bp-dialog" role="dialog" aria-modal="true" aria-labelledby="mdv-bp-title" tabindex="-1">
        <div class="mdv-bp-header">
          <div class="mdv-bp-title-wrap">
            <span class="mdv-bp-title-icon" aria-hidden="true">↗</span>
            <h3 id="mdv-bp-title" class="mdv-bp-title">Abrir enlace en navegador</h3>
          </div>
          <div class="mdv-bp-header-actions">
            <button type="button" class="mdv-bp-icon-btn" data-bp-refresh title="Volver a escanear navegadores instalados (R)">↻</button>
            <kbd class="mdv-kbd">Esc</kbd>
            <button type="button" class="mdv-bp-icon-btn" data-bp-close title="Cerrar (Esc)">✕</button>
          </div>
        </div>
        <div class="mdv-bp-url-box">
          <span class="mdv-bp-url-text" data-bp-url></span>
          <button type="button" class="mdv-bp-copy-btn" data-bp-copy title="Copiar URL al portapapeles (C)">Copiar</button>
        </div>
        <div class="mdv-bp-list" role="listbox" data-bp-list></div>
        <div class="mdv-bp-footer">
          <span><kbd class="mdv-kbd">↑↓</kbd> elegir</span>
          <span><kbd class="mdv-kbd">Enter</kbd> abrir</span>
          <span><kbd class="mdv-kbd">Shift+Enter</kbd> privado</span>
          <span><kbd class="mdv-kbd">1-9</kbd> directo</span>
          <span><kbd class="mdv-kbd">C</kbd> copiar</span>
        </div>
      </div>
    `;

    backdrop.addEventListener('mousedown', (ev) => {
      if (ev.target === backdrop) {
        ev.preventDefault();
        closeBrowserPicker({ restoreTerminalFocus: true });
      }
    });

    backdrop.addEventListener('click', async (ev) => {
      const closeBtn = ev.target.closest('[data-bp-close]');
      if (closeBtn) {
        ev.preventDefault();
        closeBrowserPicker({ restoreTerminalFocus: true });
        return;
      }

      const refreshBtn = ev.target.closest('[data-bp-refresh]');
      if (refreshBtn) {
        ev.preventDefault();
        await loadAndRenderBrowserPickerList(true);
        return;
      }

      const copyBtn = ev.target.closest('[data-bp-copy]');
      if (copyBtn) {
        ev.preventDefault();
        if (bpState.url) {
          await copyTextToClipboard(bpState.url);
          showToast('Enlace copiado al portapapeles');
          closeBrowserPicker({ restoreTerminalFocus: true });
        }
        return;
      }

      const privBtn = ev.target.closest('[data-bp-private-idx]');
      if (privBtn) {
        ev.preventDefault();
        ev.stopPropagation();
        const idx = Number(privBtn.getAttribute('data-bp-private-idx'));
        if (Number.isInteger(idx) && bpState.browsers[idx]) {
          await launchBrowserFromPicker(idx, true);
        }
        return;
      }

      const itemBtn = ev.target.closest('[data-bp-idx]');
      if (itemBtn) {
        ev.preventDefault();
        const idx = Number(itemBtn.getAttribute('data-bp-idx'));
        if (Number.isInteger(idx) && bpState.browsers[idx]) {
          await launchBrowserFromPicker(idx, Boolean(ev.shiftKey));
        }
      }
    });

    document.body.appendChild(backdrop);
    browserPickerBackdropEl = backdrop;
    return backdrop;
  }

  function updateBrowserPickerSelectionUi() {
    if (!browserPickerBackdropEl) return;
    const rows = browserPickerBackdropEl.querySelectorAll('[data-bp-idx]');
    rows.forEach((row) => {
      const idx = Number(row.getAttribute('data-bp-idx'));
      const active = idx === bpState.selectedIndex;
      row.classList.toggle('is-selected', active);
      row.setAttribute('aria-selected', active ? 'true' : 'false');
      if (active) {
        row.scrollIntoView({ block: 'nearest' });
      }
    });
  }

  function renderBrowserPickerList() {
    if (!browserPickerBackdropEl) return;
    const listEl = browserPickerBackdropEl.querySelector('[data-bp-list]');
    if (!listEl) return;
    const preferredId = localStorage.getItem('mdv-preferred-browser') || '';

    if (!bpState.browsers.length) {
      listEl.innerHTML = `<div class="mdv-bp-loading">No se encontraron navegadores instalados.</div>`;
      return;
    }

    listEl.innerHTML = bpState.browsers
      .map((b, idx) => {
        const active = idx === bpState.selectedIndex;
        const isPref = preferredId && b.id === preferredId && !b.isDefaultFallback;
        const numHint = idx < 9 ? `<kbd class="mdv-kbd mdv-bp-num">${idx + 1}</kbd>` : '';
        const prefBadge = isPref ? `<span class="mdv-bp-pref-pill">Reciente</span>` : '';
        const privBtn = b.supportsPrivate
          ? `<span role="button" tabindex="-1" class="mdv-bp-priv-btn" data-bp-private-idx="${idx}" title="Abrir en ventana privada / incógnito">Privado</span>`
          : '';
        return `
          <div class="mdv-bp-item${active ? ' is-selected' : ''}" role="option" aria-selected="${active ? 'true' : 'false'}" data-bp-idx="${idx}" data-kind="${escapeHtmlAttr(b.kind || 'default')}">
            <span class="mdv-bp-brand">${renderBrowserBrandSvg(b.kind)}</span>
            <span class="mdv-bp-name-wrap">
              <span class="mdv-bp-name">${escapeHtmlText(b.name)}</span>
              ${prefBadge}
            </span>
            <span class="mdv-bp-right">
              ${privBtn}
              ${numHint}
            </span>
          </div>
        `;
      })
      .join('');
  }

  async function loadAndRenderBrowserPickerList(forceRefresh = false) {
    const backdrop = ensureBrowserPickerDom();
    const listEl = backdrop.querySelector('[data-bp-list]');
    if (forceRefresh || !cachedInstalledBrowsers) {
      if (listEl) {
        listEl.innerHTML = `<div class="mdv-bp-loading">Detectando navegadores instalados en el sistema…</div>`;
      }
    }
    const browsers = await fetchInstalledBrowsers(forceRefresh);
    bpState.browsers = browsers;
    const preferredId = localStorage.getItem('mdv-preferred-browser') || '';
    const prefIdx = preferredId ? browsers.findIndex((b) => b.id === preferredId) : -1;
    bpState.selectedIndex = prefIdx >= 0 ? prefIdx : 0;
    renderBrowserPickerList();
  }

  async function launchBrowserFromPicker(index, privateWindow = false) {
    if (bpState.launching) return;
    const browser = bpState.browsers[index];
    const targetUrl = bpState.url;
    if (!browser || !targetUrl) return;
    bpState.launching = true;
    try {
      localStorage.setItem('mdv-preferred-browser', browser.id);
      const usePriv = Boolean(privateWindow && browser.supportsPrivate);
      const res = await fetch('/api/open-browser', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          url: targetUrl,
          browserId: browser.id,
          privateWindow: usePriv
        })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) {
        showToast(data?.error || 'No se pudo abrir el navegador');
        bpState.launching = false;
        return;
      }
      closeBrowserPicker({ restoreTerminalFocus: true });
      const label = data.browserName || browser.name;
      showToast(usePriv ? `Abriendo en ${label} (privado)` : `Abriendo en ${label}`);
    } catch {
      showToast('Error de red al abrir el navegador');
    } finally {
      bpState.launching = false;
    }
  }

  function closeBrowserPicker({ restoreTerminalFocus = true } = {}) {
    if (!browserPickerBackdropEl) return;
    bpState.open = false;
    bpState.launching = false;
    const hadFocusInside =
      document.activeElement && browserPickerBackdropEl.contains(document.activeElement);
    browserPickerBackdropEl.hidden = true;
    if (restoreTerminalFocus && focusZone === 'terminal') {
      requestAnimationFrame(() => {
        activeTermPane()?.term?.focus?.();
      });
    } else if (hadFocusInside) {
      document.activeElement?.blur?.();
    }
  }

  async function openBrowserPicker(rawUrl) {
    const url = normalizeTerminalUrl(rawUrl);
    if (!url) return;
    const now = performance.now();
    if (bpState.open && bpState.url === url && now - bpState.lastOpenedAt < 180) {
      return;
    }
    bpState.lastOpenedAt = now;
    bpState.lastOpenedUrl = url;
    bpState.url = url;
    bpState.open = true;
    bpState.launching = false;

    closeSettingsMenu({ restoreTerminalFocus: false });
    closeHomeMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    if (activeOpenCombobox) activeOpenCombobox.close({ restoreTerminalFocus: false });

    const backdrop = ensureBrowserPickerDom();
    const urlEl = backdrop.querySelector('[data-bp-url]');
    if (urlEl) {
      urlEl.textContent = url;
      urlEl.title = url;
    }
    backdrop.hidden = false;
    const dialogEl = backdrop.querySelector('.mdv-bp-dialog');
    dialogEl?.focus?.({ preventScroll: true });

    await loadAndRenderBrowserPickerList(false);
  }

  async function handleBrowserPickerKeydown(e) {
    if (!isBrowserPickerOpen()) return;
    const key = e.key || '';
    const kLow = key.toLowerCase();

    if (key === 'Escape') {
      e.preventDefault();
      e.stopPropagation();
      closeBrowserPicker({ restoreTerminalFocus: true });
      return;
    }

    if (key === 'ArrowDown' || (!e.ctrlKey && !e.metaKey && !e.altKey && kLow === 'j') || (key === 'Tab' && !e.shiftKey)) {
      e.preventDefault();
      e.stopPropagation();
      if (bpState.browsers.length > 0) {
        bpState.selectedIndex = (bpState.selectedIndex + 1) % bpState.browsers.length;
        updateBrowserPickerSelectionUi();
      }
      return;
    }

    if (key === 'ArrowUp' || (!e.ctrlKey && !e.metaKey && !e.altKey && kLow === 'k') || (key === 'Tab' && e.shiftKey)) {
      e.preventDefault();
      e.stopPropagation();
      if (bpState.browsers.length > 0) {
        bpState.selectedIndex = (bpState.selectedIndex - 1 + bpState.browsers.length) % bpState.browsers.length;
        updateBrowserPickerSelectionUi();
      }
      return;
    }

    if (key === 'Enter') {
      e.preventDefault();
      e.stopPropagation();
      if (bpState.browsers.length > 0) {
        await launchBrowserFromPicker(bpState.selectedIndex, Boolean(e.shiftKey || (isMacPlatform && e.metaKey)));
      }
      return;
    }

    if (isMacPlatform && e.metaKey && !e.ctrlKey && !e.altKey && kLow === 'c') {
      e.preventDefault();
      e.stopPropagation();
      if (bpState.url) {
        await copyTextToClipboard(bpState.url);
        showToast('Enlace copiado al portapapeles');
        closeBrowserPicker({ restoreTerminalFocus: true });
      }
      return;
    }

    if (!e.ctrlKey && !e.metaKey && !e.altKey && /^[1-9]$/.test(key)) {
      const idx = Number(key) - 1;
      if (idx >= 0 && idx < bpState.browsers.length) {
        e.preventDefault();
        e.stopPropagation();
        await launchBrowserFromPicker(idx, Boolean(e.shiftKey));
      }
      return;
    }

    if (!e.ctrlKey && !e.metaKey && !e.altKey && kLow === 'c') {
      e.preventDefault();
      e.stopPropagation();
      if (bpState.url) {
        await copyTextToClipboard(bpState.url);
        showToast('Enlace copiado al portapapeles');
        closeBrowserPicker({ restoreTerminalFocus: true });
      }
      return;
    }

    if (!e.ctrlKey && !e.metaKey && !e.altKey && kLow === 'r') {
      e.preventDefault();
      e.stopPropagation();
      await loadAndRenderBrowserPickerList(true);
      return;
    }
  }

  function normalizeTerminalUrl(raw) {
    const trimmed = String(raw || '').trim();
    if (!trimmed) return '';
    if (/^https?:\/\//i.test(trimmed)) return trimmed;
    if (/^(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\]):\d{2,5}(?:\/|$)/i.test(trimmed)) {
      const normalizedHost = trimmed.replace(/^0\.0\.0\.0:/, 'localhost:');
      return `http://${normalizedHost}`;
    }
    return '';
  }

  function trimTrailingUrlPunctuation(rawMatch) {
    let s = rawMatch;
    while (s.length > 4) {
      const last = s[s.length - 1];
      if ('. ,;:!?\'"`>'.includes(last)) {
        s = s.slice(0, -1);
        continue;
      }
      if (last === ')') {
        const opens = (s.match(/\(/g) || []).length;
        const closes = (s.match(/\)/g) || []).length;
        if (closes > opens) {
          s = s.slice(0, -1);
          continue;
        }
      }
      if (last === ']') {
        const opens = (s.match(/\[/g) || []).length;
        const closes = (s.match(/\]/g) || []).length;
        if (closes > opens) {
          s = s.slice(0, -1);
          continue;
        }
      }
      if (last === '}') {
        const opens = (s.match(/\{/g) || []).length;
        const closes = (s.match(/\}/g) || []).length;
        if (closes > opens) {
          s = s.slice(0, -1);
          continue;
        }
      }
      break;
    }
    return s;
  }

  const TERMINAL_URL_RE =
    /(?:https?:\/\/[^\s<>"'`\x00-\x1f\x7f]+|(?<![a-zA-Z0-9._/-])(?:localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\]):\d{2,5}(?:\/[^\s<>"'`\x00-\x1f\x7f]*)?)/gi;

  function registerTerminalLinkProvider(term, getPane) {
    if (!term || typeof term.registerLinkProvider !== 'function') return null;
    let workCell = null;

    return term.registerLinkProvider({
      provideLinks(bufferLineNumber, callback) {
        try {
          const buf = term.buffer?.active;
          if (!buf) {
            callback(undefined);
            return;
          }
          const targetRow = bufferLineNumber - 1;
          if (targetRow < 0 || targetRow >= buf.length) {
            callback(undefined);
            return;
          }

          let startRow = targetRow;
          let stepsBack = 0;
          while (startRow > 0 && stepsBack < 16 && buf.getLine(startRow)?.isWrapped) {
            startRow--;
            stepsBack++;
          }

          let endRow = targetRow;
          let stepsFwd = 0;
          while (endRow + 1 < buf.length && stepsFwd < 16 && buf.getLine(endRow + 1)?.isWrapped) {
            endRow++;
            stepsFwd++;
          }

          if (!workCell && typeof buf.getNullCell === 'function') {
            workCell = buf.getNullCell();
          }

          const mapRow = [];
          const mapColStart = [];
          const mapColEnd = [];
          let text = '';

          for (let r = startRow; r <= endRow; r++) {
            const line = buf.getLine(r);
            if (!line) continue;

            if (workCell && typeof line.getCell === 'function') {
              let lastWrittenCol = -1;
              for (let c = line.length - 1; c >= 0; c--) {
                line.getCell(c, workCell);
                if (workCell.getWidth() === 0) continue;
                if (workCell.getCode() !== 0 || workCell.getChars() !== '') {
                  lastWrittenCol = c;
                  break;
                }
              }
              for (let c = 0; c <= lastWrittenCol; c++) {
                line.getCell(c, workCell);
                const w = workCell.getWidth();
                if (w === 0) continue;
                const ch = workCell.getChars() || ' ';
                const endCol = c + Math.max(1, w) - 1;
                for (let u = 0; u < ch.length; u++) {
                  mapRow.push(r);
                  mapColStart.push(c);
                  mapColEnd.push(endCol);
                }
                text += ch;
              }
            } else {
              const rowStr = line.translateToString(true);
              for (let c = 0; c < rowStr.length; c++) {
                mapRow.push(r);
                mapColStart.push(c);
                mapColEnd.push(c);
              }
              text += rowStr;
            }
          }

          if (!text) {
            callback(undefined);
            return;
          }

          TERMINAL_URL_RE.lastIndex = 0;
          const links = [];
          let match;
          while ((match = TERMINAL_URL_RE.exec(text)) !== null) {
            const cleaned = trimTrailingUrlPunctuation(match[0]);
            if (!cleaned) continue;
            const normalizedUrl = normalizeTerminalUrl(cleaned);
            if (!normalizedUrl) continue;

            const startIdx = match.index;
            const endIdx = startIdx + cleaned.length - 1;
            if (endIdx < startIdx || endIdx >= mapRow.length) continue;

            const sRow = mapRow[startIdx];
            const eRow = mapRow[endIdx];
            if (targetRow < sRow || targetRow > eRow) continue;

            links.push({
              text: cleaned,
              range: {
                start: { x: mapColStart[startIdx] + 1, y: sRow + 1 },
                end: { x: mapColEnd[endIdx] + 1, y: eRow + 1 }
              },
              decorations: {
                pointerCursor: true,
                underline: true
              },
              activate(ev) {
                const pane = getPane?.();
                const run = () => openBrowserPicker(normalizedUrl);
                if (pane?.handleTerminalLinkActivate) {
                  pane.handleTerminalLinkActivate(ev, run);
                  return;
                }
                if (term.hasSelection()) return;
                if (ev && typeof ev.button === 'number' && ev.button !== 0) return;
                run();
              }
            });
          }

          callback(links.length > 0 ? links : undefined);
        } catch {
          callback(undefined);
        }
      }
    });
  }

  // Rutas `.md` impresas en la terminal (p. ej. `docs/PLAN.md`) -> abren el panel Markdown.
  const TERMINAL_MD_PATH_RE = /(?<![\w./:@~-])(?:~\/|\.{1,2}\/|\/)?(?:[\w.@+-]+\/)*[\w.@+-]+\.(?:md|markdown|mdx)(?![\w/])/g;

  // La resolución (`~`, rutas relativas al cwd, WSL) y la comprobación de existencia las hace el servidor.
  async function openTerminalMdPath(rawPath, pane) {
    let data = null;
    try {
      const res = await fetch('/api/resolve-md', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          path: rawPath,
          cwd: pane?.liveCwd || pane?.cwd || pane?.localCwd || '',
          wslDistro: pane?.wslDistro || undefined
        })
      });
      data = await res.json();
    } catch {
      showToast('No se pudo resolver la ruta del Markdown');
      return;
    }
    if (!data?.exists) {
      showToast(`No existe ${rawPath}`);
      return;
    }
    await openMarkdownBeside(pane?.id, data.path);
  }

  function registerTerminalMdPathProvider(term, getPane) {
    if (!term || typeof term.registerLinkProvider !== 'function') return null;
    return term.registerLinkProvider({
      provideLinks(bufferLineNumber, callback) {
        try {
          const line = term.buffer?.active?.getLine(bufferLineNumber - 1);
          if (!line) return callback(undefined);
          const text = line.translateToString(true);
          if (!text || !/\.(?:md|markdown|mdx)/i.test(text)) return callback(undefined);
          TERMINAL_MD_PATH_RE.lastIndex = 0;
          const links = [];
          let m;
          while ((m = TERMINAL_MD_PATH_RE.exec(text)) !== null) {
            const raw = m[0];
            const start = m.index;
            links.push({
              text: raw,
              range: {
                start: { x: start + 1, y: bufferLineNumber },
                end: { x: start + raw.length, y: bufferLineNumber }
              },
              decorations: { pointerCursor: true, underline: true },
              activate(ev) {
                const pane = getPane?.();
                const run = () => openTerminalMdPath(raw, pane);
                if (pane?.handleTerminalLinkActivate) {
                  pane.handleTerminalLinkActivate(ev, run);
                  return;
                }
                if (term.hasSelection()) return;
                if (ev && typeof ev.button === 'number' && ev.button !== 0) return;
                run();
              }
            });
          }
          callback(links.length ? links : undefined);
        } catch {
          callback(undefined);
        }
      }
    });
  }

  window.addEventListener('resize', () => {
    activeOpenCombobox?.positionPopover?.();
    if (isWslMenuOpen()) positionWslPopover();
  });

  // Watch OS monitor DPI / Retina <-> external monitor transitions where CSS size doesn't change
  (function watchDevicePixelRatioChanges() {
    if (typeof window.matchMedia !== 'function') return;
    let dprMql = null;
    const onDprChange = () => {
      bindDprMedia();
      if (termPanes.size > 0) {
        requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
      }
    };
    function bindDprMedia() {
      try {
        if (dprMql) {
          if (typeof dprMql.removeEventListener === 'function') {
            dprMql.removeEventListener('change', onDprChange);
          } else if (typeof dprMql.removeListener === 'function') {
            dprMql.removeListener(onDprChange);
          }
        }
        const curDpr = window.devicePixelRatio || 1;
        dprMql = window.matchMedia(`(resolution: ${curDpr}dppx)`);
        if (dprMql) {
          if (typeof dprMql.addEventListener === 'function') {
            dprMql.addEventListener('change', onDprChange);
          } else if (typeof dprMql.addListener === 'function') {
            dprMql.addListener(onDprChange);
          }
        }
      } catch {}
    }
    bindDprMedia();
  })();

  let wslCombobox = null;
  let uiScaleCombobox = null;
  let fontPtCombobox = null;
  let termFontCombobox = null;
  let themeCombobox = null;
  let cuTeamCombobox = null;
  let cuAreaCombobox = null;
  let cuGroupCombobox = null;
  let gcalRangeCombobox = null;
  let gmailFilterCombobox = null;
  let ghProjectCombobox = null;
  let ghPrFilterCombobox = null;

  function applyTermFont(fontKey, persist = true) {
    const validKey = TERM_FONTS[fontKey] ? fontKey : 'iosevka';
    currentTermFontKey = validKey;
    if (termFontSelect) termFontSelect.value = validKey;
    termFontCombobox?.syncFromSelect();
    localStorage.setItem('mdv-term-font', validKey);

    const stack = resolveTermFontStack(validKey);
    const termPx = computeTermFontSize(zoomPercent);
    const probes = TERM_FONTS[validKey]?.probes || [];

    const refreshAllTerms = () => {
      for (const tp of termPanes.values()) {
        tp.needsFontRefit = true;
        if (tp.term) {
          tp.term.options.fontFamily = stack;
          if (!isPaneEffectivelyHidden(tp)) {
            tp.fitTerminal?.(false, { repaint: true });
          }
        }
      }
    };

    refreshAllTerms();
    if (document.fonts?.load && probes.length) {
      loadedTermFontKeys.delete(validKey);
      ensureTerminalFontLoaded(validKey, termPx);
    }

    if (persist) {
      savePrefs({ term_font: validKey });
      showToast(`Fuente: ${TERM_FONTS[validKey].label}`);
    }
  }

  function currentThemeName() {
    return document.documentElement.getAttribute('data-theme') || 'tokyo';
  }

  function applyTheme(theme, rerender) {
    document.documentElement.setAttribute('data-theme', theme);
    if (themeSelect) themeSelect.value = theme;
    themeCombobox?.syncFromSelect();
    localStorage.setItem('mdv-theme', theme);

    const xtermTheme = XTERM_THEMES[theme] || XTERM_THEMES.tokyo;
    for (const tp of termPanes.values()) {
      if (tp.term) tp.term.options.theme = xtermTheme;
    }

    if (rerender) {
      savePrefs({ theme });
      for (const mp of mdPanes.values()) {
        renderMermaidDiagrams(mp.article);
      }
    }
  }

  function cycleTheme() {
    const cur = currentThemeName();
    const next = THEMES[(THEMES.indexOf(cur) + 1) % THEMES.length];
    applyTheme(next, true);
    showToast(`Tema: ${next}`);
  }

  function ptToCssPx(pt) {
    return Math.max(6, Math.min(36, +((Number(pt) || 11) * (4 / 3)).toFixed(2)));
  }

  function computeTermFontSize() {
    return ptToCssPx(fontPt);
  }

  function computeMarkdownArticlePx() {
    return +(16 * (zoomPercent / 100)).toFixed(2);
  }

  function applyUiScale(nextScale, announce = true) {
    uiScale = snapToNearestUiScale(nextScale);
    document.documentElement.style.setProperty('--ui-scale', (uiScale / 100).toFixed(2));
    if (uiScaleSelect) uiScaleSelect.value = String(uiScale);
    uiScaleCombobox?.syncFromSelect();
    localStorage.setItem('mdv-ui-scale', String(uiScale));
    requestAnimationFrame(() => fitAllTerminals());
    if (announce) {
      savePrefs({ ui_scale: uiScale });
      showToast(`Texto UI: ${uiScale}%`);
    }
  }

  function applyFontPt(nextPt, announce = true) {
    fontPt = snapToNearestPt(nextPt);
    zoomPercent = Math.round((fontPt / 11) * 100);
    if (fontPtSelect) fontPtSelect.value = String(fontPt);
    fontPtCombobox?.syncFromSelect();
    localStorage.setItem('mdv-font-pt', String(fontPt));
    localStorage.setItem('mdv-zoom', String(zoomPercent));

    const mdPx = computeMarkdownArticlePx();
    for (const mp of mdPanes.values()) {
      mp.article.style.fontSize = `${mdPx}px`;
    }
    const termPx = computeTermFontSize();
    for (const tp of termPanes.values()) {
      tp.needsFontRefit = true;
      if (tp.term) {
        tp.term.options.fontSize = termPx;
        if (!isPaneEffectivelyHidden(tp)) {
          tp.fitTerminal?.(false, { repaint: true });
        }
      }
    }

    if (announce) {
      savePrefs({ font_pt: fontPt, zoom: zoomPercent });
      showToast(`Tamaño: ${fontPt} pt`);
    }
  }

  function stepFontPt(deltaSteps) {
    const curIdx = FONT_PT_OPTIONS.indexOf(fontPt);
    const baseIdx = curIdx >= 0 ? curIdx : FONT_PT_OPTIONS.indexOf(11);
    const nextIdx = Math.max(0, Math.min(FONT_PT_OPTIONS.length - 1, baseIdx + deltaSteps));
    applyFontPt(FONT_PT_OPTIONS[nextIdx], true);
  }

  function toggleFilesPanel() {
    if (document.body.classList.contains('hide-side-zone')) toggleSideZone(false);
    const hidden = document.body.classList.toggle('hide-files');
    btnFiles?.classList.toggle('is-active', !hidden);
    localStorage.setItem('mdv-hide-files', hidden ? '1' : '0');
    if (hidden && focusZone === 'files') {
      setFocusZone('markdown', focusedMdPaneId, false);
    }
    requestAnimationFrame(() => fitAllTerminals());
  }

  function toggleTocPanel() {
    if (document.body.classList.contains('hide-side-zone')) toggleSideZone(false);
    const hidden = document.body.classList.toggle('hide-toc');
    btnToc?.classList.toggle('is-active', !hidden);
    requestAnimationFrame(() => fitAllTerminals());
  }

  function syncTabButtonsUi() {
    const sideHidden = document.body.classList.contains('hide-side-zone');
    btnToggleSideZone?.classList.toggle('is-active', !sideHidden);
    document.querySelectorAll('[data-side-tab]').forEach((btn) => {
      const isAct = btn.getAttribute('data-side-tab') === activeSideTab;
      btn.classList.toggle('is-active', isAct);
      btn.setAttribute('aria-selected', isAct ? 'true' : 'false');
    });
    document.querySelectorAll('[data-top-tab]').forEach((btn) => {
      const isAct = !sideHidden && btn.getAttribute('data-top-tab') === activeSideTab;
      btn.classList.toggle('is-active', isAct);
    });
  }

  function toggleSideZone(announce = true) {
    const hidden = document.body.classList.toggle('hide-side-zone');
    localStorage.setItem('mdv-hide-side', hidden ? '1' : '0');
    syncTabButtonsUi();
    if (hidden && focusZone !== 'terminal') {
      setFocusZone('terminal', focusedTermPaneId, false);
    }
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    scheduleSaveWorkspaceState();
    if (announce) showToast(hidden ? 'Panel lateral oculto' : 'Panel lateral visible');
  }

  const SIDE_TABS = ['clickup', 'calendar', 'mail', 'github'];
  const SIDE_TAB_LABELS = {
    markdown: 'Markdown',
    clickup: 'Clickup',
    calendar: 'Calendar',
    mail: 'Mail',
    github: 'GitHub'
  };

  function normalizeSideTabName(tabName) {
    return SIDE_TABS.includes(tabName) ? tabName : 'clickup';
  }

  function switchSideTab(tabName, { focusTab = false, announce = true } = {}) {
    const nextTab = normalizeSideTabName(tabName);
    activeSideTab = nextTab;
    localStorage.setItem('mdv-side-tab', nextTab);

    if (document.body.classList.contains('hide-side-zone')) {
      document.body.classList.remove('hide-side-zone');
      localStorage.setItem('mdv-hide-side', '0');
    }

    sideZoneEl?.setAttribute('data-active-tab', nextTab);
    if (tabMarkdownPanelEl) tabMarkdownPanelEl.hidden = nextTab !== 'markdown';
    if (tabClickupPanelEl) tabClickupPanelEl.hidden = nextTab !== 'clickup';
    if (tabCalendarPanelEl) tabCalendarPanelEl.hidden = nextTab !== 'calendar';
    if (tabMailPanelEl) tabMailPanelEl.hidden = nextTab !== 'mail';
    if (tabGithubPanelEl) tabGithubPanelEl.hidden = nextTab !== 'github';
    if (mdToolbarEl) mdToolbarEl.hidden = nextTab !== 'markdown';
    if (cuToolbarEl) cuToolbarEl.hidden = nextTab !== 'clickup';
    if (gcalToolbarEl) gcalToolbarEl.hidden = nextTab !== 'calendar';
    if (gmailToolbarEl) gmailToolbarEl.hidden = nextTab !== 'mail';
    if (ghToolbarEl) ghToolbarEl.hidden = nextTab !== 'github';
    syncTabButtonsUi();

    const wasSideZoneFocused = ['markdown', 'files', 'clickup', 'calendar', 'mail', 'github'].includes(focusZone);
    if (nextTab === 'clickup') {
      ensureClickUpBootstrapped();
      if (focusTab || wasSideZoneFocused) {
        setFocusZone('clickup', null, false);
      }
    } else if (nextTab === 'calendar') {
      ensureGoogleCalendarBootstrapped();
      if (focusTab || wasSideZoneFocused) {
        setFocusZone('calendar', null, false);
      }
    } else if (nextTab === 'mail') {
      ensureGmailBootstrapped();
      if (focusTab || wasSideZoneFocused) {
        setFocusZone('mail', null, false);
      }
    } else if (nextTab === 'github') {
      const wasLoaded = ghState.loadedOnce;
      ensureGitHubBootstrapped();
      if (
        wasLoaded &&
        ghState.connected &&
        !ghState.loading &&
        Date.now() - (ghState.lastFetchedAt || 0) >= 180000
      ) {
        loadGitHubOverview({ refresh: false, silent: true });
      }
      if (focusTab || wasSideZoneFocused) {
        setFocusZone('github', null, false);
      }
    }

    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    scheduleSaveWorkspaceState();
    if (announce) showToast(`Tab: ${SIDE_TAB_LABELS[nextTab] || 'Clickup'}`);
  }

  function toggleWideMode() {
    const wide = document.body.classList.toggle('wide-mode');
    btnWide?.classList.toggle('is-active', wide);
    localStorage.setItem('mdv-wide', wide ? '1' : '0');
    showToast(wide ? 'Ancho: expandido' : 'Ancho: lectura');
  }

  function fitAllTerminals(forceSend = false, { repaint = false, deferPtyResize = false } = {}) {
    for (const tp of termPanes.values()) {
      if (isPaneEffectivelyHidden(tp)) continue;
      if (zoomedTermPaneId && tp.id !== zoomedTermPaneId) continue;
      tp.fitTerminal?.(forceSend, { repaint, deferPtyResize });
    }
  }

  let lastTermWakeRecoveryAt = 0;
  let lastTermWatchdogWall = Date.now();
  let termWatchdogTick = 0;
  let termRepaintTimers = [];
  let winFocusRepaintRaf = 0;
  let lastWinFocusRepaintAt = 0;

  function scheduleLightweightVisibleRepaint() {
    const now = Date.now();
    if (winFocusRepaintRaf || now - lastWinFocusRepaintAt < 180) return;
    lastWinFocusRepaintAt = now;
    winFocusRepaintRaf = requestAnimationFrame(() => {
      winFocusRepaintRaf = 0;
      if (document.visibilityState === 'hidden') return;
      for (const tp of termPanes.values()) {
        if (isPaneEffectivelyHidden(tp)) continue;
        if (zoomedTermPaneId && tp.id !== zoomedTermPaneId) continue;
        tp.refreshCanvas?.();
      }
    });
  }

  function scheduleVisibleTerminalsRepaint(forceSendFirst = false) {
    for (const t of termRepaintTimers) clearTimeout(t);
    termRepaintTimers = [];
    if (document.visibilityState === 'hidden') return;
    requestAnimationFrame(() => {
      if (document.visibilityState === 'hidden') return;
      fitAllTerminals(forceSendFirst, { repaint: true });
    });
    termRepaintTimers.push(
      setTimeout(() => {
        if (document.visibilityState !== 'hidden') {
          fitAllTerminals(false, { repaint: true });
        }
      }, 65),
      setTimeout(() => {
        if (document.visibilityState !== 'hidden') {
          fitAllTerminals(false, { repaint: true });
        }
      }, 190)
    );
  }

  function recoverAllTerminals({ afterWake = false, repaint = afterWake, clearAtlas = afterWake } = {}) {
    const now = Date.now();
    const minInterval = afterWake ? 0 : 2000;
    const shouldCheckConn = afterWake || now - lastTermWakeRecoveryAt >= minInterval;
    if (clearAtlas) {
      for (const tp of termPanes.values()) {
        if (!isPaneEffectivelyHidden(tp)) {
          try {
            tp.term?.clearTextureAtlas?.();
          } catch {}
        }
      }
    }
    if (shouldCheckConn) {
      lastTermWakeRecoveryAt = now;
      for (const tp of termPanes.values()) {
        tp.ensureHealthyConnection?.({ afterWake, repaint: repaint && !isPaneEffectivelyHidden(tp) });
      }
    } else if (repaint) {
      for (const tp of termPanes.values()) {
        if (!isPaneEffectivelyHidden(tp)) {
          tp.refreshCanvas?.();
        }
      }
    }
    if (repaint) {
      scheduleVisibleTerminalsRepaint(afterWake);
    }
  }

  setInterval(() => {
    const now = Date.now();
    const wallElapsed = now - lastTermWatchdogWall;
    lastTermWatchdogWall = now;
    termWatchdogTick = (termWatchdogTick + 1) >>> 0;

    // Detect OS sleep / hibernate / VM suspend (5s interval jumped > 13s)
    if (wallElapsed > 13000) {
      recoverAllTerminals({ afterWake: true, repaint: true, clearAtlas: true });
      return;
    }
    // Continuously resolve missing Claude session IDs across all panes (including hidden & parked tabs)
    // so `workspace-state.json` always has the exact `--resume` UUID saved before any close or update!
    for (const tp of termPanes.values()) {
      if (
        tp.claudeActive &&
        !tp.resumedClaudeSessionId &&
        !tp.pendingAutoResumeClaude &&
        !tp.dedicatedInstabox
      ) {
        resolveClaudeSessionIdForPane(tp);
      }
    }
    if (document.visibilityState !== 'hidden' && termWatchdogTick % 4 === 0) {
      for (const tp of termPanes.values()) {
        tp.ensureHealthyConnection?.({ afterWake: false, repaint: false });
      }
    }
  }, 5000);

  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') {
      const slept = Date.now() - lastTermWatchdogWall > 10000;
      lastTermWatchdogWall = Date.now();
      recoverAllTerminals({ afterWake: slept, repaint: true, clearAtlas: true });
    }
  });
  function restoreTerminalDomFocusOnWindowActivate() {
    if (focusZone !== 'terminal') return;
    if (modalEl && !modalEl.hidden) return;
    if (document.querySelector('.mdv-event-alert-backdrop, .mdv-quick-picker-backdrop')) return;
    const ae = document.activeElement;
    if (
      ae &&
      (ae.matches?.('input, textarea:not(.xterm-helper-textarea), select, [contenteditable="true"]') ||
        ae.closest?.('.mdv-term-search'))
    ) {
      return;
    }
    const tp = activeTermPane();
    if (tp && !tp.isHidden && tp.term?.textarea && ae !== tp.term.textarea) {
      tp.term.focus();
    }
  }

  window.addEventListener('blur', () => {
    lastWindowBlurAt = Date.now();
    if (isDraggingSplit) {
      isDraggingSplit = false;
      requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    }
  });
  window.addEventListener('focus', () => {
    lastWindowFocusAt = Date.now();
    restoreTerminalDomFocusOnWindowActivate();
    if (document.visibilityState !== 'hidden') {
      recoverAllTerminals({ afterWake: false, repaint: false, clearAtlas: false });
      scheduleLightweightVisibleRepaint();
    }
  });
  window.addEventListener('pageshow', () => {
    recoverAllTerminals({ afterWake: true, repaint: true, clearAtlas: true });
  });
  window.addEventListener('online', () => {
    recoverAllTerminals({ afterWake: true, repaint: true, clearAtlas: false });
  });
  window.addEventListener('paste', (ev) => {
    if (ev.defaultPrevented) return;
    const tgt = ev.target;
    if (
      tgt &&
      (tgt.matches?.('input, textarea, select, [contenteditable="true"]') ||
        tgt.closest?.('.mdv-terminal-wrap, .mdv-term-search, [contenteditable="true"]'))
    ) {
      return;
    }
    if (focusZone !== 'terminal') return;
    const tp = activeTermPane();
    if (!tp || tp.isHidden || typeof tp.pasteText !== 'function') return;
    const pasted = ev.clipboardData?.getData('text/plain') ?? '';
    if (!pasted) return;
    ev.preventDefault();
    tp.term?.focus?.();
    tp.pasteText(pasted);
  });
  window.__mdvOnNativeWindowRestore = (fromMinimize = false) => {
    lastWindowFocusAt = Date.now();
    restoreTerminalDomFocusOnWindowActivate();
    if (fromMinimize) {
      recoverAllTerminals({ afterWake: true, repaint: true, clearAtlas: true });
    } else {
      recoverAllTerminals({ afterWake: false, repaint: false, clearAtlas: false });
      scheduleLightweightVisibleRepaint();
    }
  };
  window.__mdvRecoverAfterGpuReset = () => {
    window.__mdvLogClientError?.(
      'WEBVIEW2_GPU_CANVAS_RECOVERY',
      'Rebuilding visible terminal 2D canvases after GPU process reset',
      {},
      'WARN'
    );
    recoverAllTerminals({ afterWake: true, repaint: true, clearAtlas: true });
  };

  // Draggable Main Resizer between [Principal Terminal Zone] (Left) and [Side Tab Panel] (Right)
  const savedSideWidth = localStorage.getItem('mdv-side-width');
  if (savedSideWidth && workspaceEl) {
    workspaceEl.style.setProperty('--mdv-side-width', savedSideWidth);
  }

  zoneResizerEl?.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    isDraggingSplit = true;
    try { zoneResizerEl.setPointerCapture(e.pointerId); } catch {}
    zoneResizerEl.classList.add('is-dragging');
    let dragRaf = 0;
    let finished = false;
    const onMove = (ev) => {
      const clientX = ev.clientX;
      if (dragRaf) return;
      dragRaf = requestAnimationFrame(() => {
        dragRaf = 0;
        if (!workspaceEl) return;
        const wsRect = workspaceEl.getBoundingClientRect();
        if (wsRect.width <= 0) return;
        const rightWidth = Math.max(320, Math.min(wsRect.width * 0.74, wsRect.right - clientX));
        const pct = `${((rightWidth / wsRect.width) * 100).toFixed(2)}vw`;
        workspaceEl.style.setProperty('--mdv-side-width', pct);
        localStorage.setItem('mdv-side-width', pct);
        fitAllTerminals(false, { repaint: true, deferPtyResize: true });
      });
    };
    const onUp = () => {
      if (finished) return;
      finished = true;
      isDraggingSplit = false;
      if (dragRaf) cancelAnimationFrame(dragRaf);
      zoneResizerEl.classList.remove('is-dragging');
      zoneResizerEl.removeEventListener('pointermove', onMove);
      zoneResizerEl.removeEventListener('pointerup', onUp);
      zoneResizerEl.removeEventListener('pointercancel', onUp);
      zoneResizerEl.removeEventListener('lostpointercapture', onUp);
      fitAllTerminals(false, { repaint: true });
    };
    zoneResizerEl.addEventListener('pointermove', onMove);
    zoneResizerEl.addEventListener('pointerup', onUp);
    zoneResizerEl.addEventListener('pointercancel', onUp);
    zoneResizerEl.addEventListener('lostpointercapture', onUp);
  });

  zoneResizerEl?.addEventListener('dblclick', () => {
    workspaceEl?.style.setProperty('--mdv-side-width', '46vw');
    localStorage.setItem('mdv-side-width', '46vw');
    requestAnimationFrame(() => fitAllTerminals());
    showToast('Proporción restablecida');
  });

  // =========================================================================
  // PANE FACTORIES (SEPARATED MARKDOWN ZONE vs TERMINAL ZONE)
  // =========================================================================
  function sanitizeCssColor(raw) {
    const s = String(raw || '').trim();
    if (!s) return '';
    if (/^#[0-9a-fA-F]{3,8}$/.test(s)) return s;
    if (/^(rgba?|hsla?)\([^;{}<>"]+\)$/i.test(s)) return s;
    return '';
  }

  function buildPaneHeaderHtml(
    id,
    kind,
    titleText,
    taskMeta = null,
    worktreeMeta = null,
    instaboxName = null,
    wslDistroName = null
  ) {
    if (kind === 'terminal') {
      let leftBadge = `<span class="mdv-term-glyph">&gt;_</span>`;
      const safeStatusColor = sanitizeCssColor(taskMeta?.statusColor);
      const colorStyleAttr = safeStatusColor
        ? ` style="--task-status-color:${escapeHtmlAttr(safeStatusColor)}" data-has-status-color="1"`
        : '';
      const hasTaskLink = Boolean(taskMeta?.url || taskMeta?.id || worktreeMeta?.taskId);
      const taskClickCls = hasTaskLink ? ' is-clickable' : '';
      if (worktreeMeta) {
        const wtCodeLabel = worktreeMeta.code
          ? `${worktreeMeta.code}/${worktreeMeta.repo}`
          : worktreeMeta.repo || 'worktree';
        const baseTip = taskMeta?.status
          ? `${taskMeta.status} · ${worktreeMeta.path || ''}`
          : worktreeMeta.path || '';
        const tip = hasTaskLink ? `${baseTip} — clic para abrir tarea en ClickUp` : baseTip;
        leftBadge = `<span class="mdv-term-task-badge is-worktree${taskClickCls}" data-pane-task-badge="${id}"${colorStyleAttr} title="${escapeHtmlAttr(tip)}">⎇ ${escapeHtmlAttr(wtCodeLabel)}</span>`;
      } else if (taskMeta) {
        const baseTip = taskMeta.status ? `Estado en ClickUp: ${taskMeta.status}` : taskMeta.code;
        const tip = `${baseTip} — clic para abrir tarea en ClickUp`;
        leftBadge = `<span class="mdv-term-task-badge${taskClickCls}" data-pane-task-badge="${id}"${colorStyleAttr} title="${escapeHtmlAttr(tip)}">${escapeHtmlAttr(taskMeta.code)}</span>`;
      }
      const showWslBadge = Boolean(wslDistroName && !instaboxName && hasMultipleOpenTerminalTypes());
      const wslBadge = `<button type="button" class="mdv-term-wsl-badge" data-pane-wsl-badge="${id}" title="${escapeHtmlAttr(
        wslDistroName ? `Instancia WSL: ${wslDistroName} (clic para cambiar)` : 'Cambiar instancia WSL'
      )}"${showWslBadge ? '' : ' hidden'}>${escapeHtmlAttr(wslDistroName || '')}</button>`;
      const ibxBadge = `<button type="button" class="mdv-term-ibx-badge" data-pane-ibx-badge="${id}"${instaboxName ? '' : ' hidden'}>☁ ${escapeHtmlAttr(instaboxName || '')}</button>`;
      const setHomeBtn =
        !taskMeta && !worktreeMeta
          ? `<button type="button" class="mdv-pane-btn mdv-set-home-btn" data-pane-set-home="${id}" hidden title="Establecer este directorio como nuevo Home de Markdown"><svg viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"><path d="M2.2 7.5 8 2.6l5.8 4.9"/><path d="M4.2 6.7v6.3h7.6V6.7"/></svg><span>Nuevo Home</span></button>`
          : '';
      const wtSlot =
        taskMeta && !worktreeMeta
          ? `<span class="mdv-pane-wt-slot" data-pane-wt-slot hidden></span>`
          : '';
      const hideBtn =
        taskMeta && !worktreeMeta
          ? `<button type="button" class="mdv-pane-btn" data-pane-hide="${id}" title="Ocultar terminal en 2° plano (toggle)">—</button>`
          : '';
      const zoomBtn = `<button type="button" class="mdv-pane-btn mdv-pane-zoom-btn" data-pane-zoom="${id}" title="Maximizar terminal al tamaño completo (${sc('Ctrl+Shift+X', '⌘⏎')})" aria-label="Maximizar terminal" aria-pressed="false"><svg class="mdv-icon-pane-expand" width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"><path d="M7.5 1.5h3v3M4.5 10.5h-3v-3M10.5 1.5 6.8 5.2M1.5 10.5l3.7-3.7"/></svg><svg class="mdv-icon-pane-restore" width="11" height="11" viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="1.35" stroke-linecap="round" stroke-linejoin="round"><path d="M10.5 4.5h-3v-3M1.5 7.5h3v3M7.5 4.5l3.3-3.3M4.5 7.5l-3.3 3.3"/></svg></button>`;
      return `
        <div class="mdv-pane-bar">
          <div class="mdv-pane-bar-left">
            <span class="mdv-pane-dot"></span>
            ${leftBadge}
            ${wslBadge}
            ${ibxBadge}
            <span class="mdv-pane-title" data-pane-title>${escapeHtmlAttr(titleText)}</span>
            <span class="mdv-pane-activity-pill" data-pane-activity hidden></span>
            <button type="button" class="mdv-md-chip" data-pane-md-chip="${id}" hidden></button>
          </div>
          <div class="mdv-pane-bar-right">
            ${setHomeBtn}
            ${wtSlot}
            <button type="button" class="mdv-pane-btn mdv-pane-move-btn" data-pane-move-menu="${id}" title="Mover este panel" aria-label="Mover panel" aria-haspopup="true"><svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 5.5h11m-3-3 3 3-3 3"/><path d="M13.5 10.5h-11m3-3-3 3 3 3"/></svg></button>
            ${hideBtn}
            ${zoomBtn}
            <button type="button" class="mdv-pane-btn" data-pane-close="${id}" data-close-kind="terminal" title="Cerrar esta terminal (${sc('Ctrl+Shift+W / Ctrl+Alt+W', '⌘W')})">✕</button>
          </div>
        </div>`;
    }
    return `
      <div class="mdv-pane-bar">
        <div class="mdv-pane-bar-left">
          <span class="mdv-pane-dot"></span>
          <span class="mdv-md-glyph" aria-hidden="true">MD</span>
          <span class="mdv-pane-title" data-pane-title>${escapeHtmlAttr(titleText)}</span>
        </div>
        <div class="mdv-pane-bar-right">
          <button type="button" class="mdv-pane-btn" data-md-toc="${id}" title="Índice del documento">Índice ▾</button>
          <button type="button" class="mdv-pane-btn" data-md-reload="${id}" title="Recargar documento">↻</button>
          <button type="button" class="mdv-pane-btn" data-md-open="${id}" title="Abrir otro .md (${sc('Alt+M', '⌘O')})">Abrir…</button>
          <button type="button" class="mdv-pane-btn mdv-pane-move-btn" data-pane-move-menu="${id}" title="Mover este panel" aria-label="Mover panel" aria-haspopup="true"><svg width="13" height="13" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 5.5h11m-3-3 3 3-3 3"/><path d="M13.5 10.5h-11m3-3-3 3 3 3"/></svg></button>
          <button type="button" class="mdv-pane-btn" data-pane-close="${id}" data-close-kind="markdown" title="Cerrar este panel Markdown (${sc('q', '⌘W o q')})">✕</button>
        </div>
      </div>`;
  }

  function escapeHtmlAttr(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function createMarkdownPane({ filePath = '', relPath = '', html = '', toc = [], tabId = '' } = {}) {
    ensureDefaultWorkspaceTab();
    const assignedTabId = String(tabId || activeWorkspaceTabId || '').trim();
    const id = `md-${nextNodeSeq++}`;
    const section = document.createElement('section');
    section.className = 'mdv-pane';
    section.setAttribute('data-pane-id', id);
    section.setAttribute('data-pane-kind', 'markdown');
    section.innerHTML = `
      ${buildPaneHeaderHtml(id, 'markdown', relPath || filePath.split('/').pop() || 'Markdown')}
      <div class="mdv-pane-scroller" data-overlayscrollbars-initialize>
        <article class="mdv-article" style="font-size:${computeMarkdownArticlePx()}px">${html}</article>
      </div>`;

    const scrollerHost = section.querySelector('.mdv-pane-scroller');
    const osInstance = OverlayScrollbars ? OverlayScrollbars(scrollerHost, OS_MAIN_OPTS) : null;
    const scroller = osInstance ? osInstance.elements().viewport : scrollerHost;
    const article = section.querySelector('.mdv-article');
    const titleEl = section.querySelector('[data-pane-title]');

    const pane = {
      type: 'pane',
      id,
      kind: 'markdown',
      tabId: assignedTabId,
      el: section,
      section,
      scrollerHost,
      osInstance,
      scroller,
      article,
      titleEl,
      filePath,
      relPath,
      toc,
      headings: [],
      carouselState: new Map(),
      carouselControllers: [],
      dispose() {
        try { osInstance?.destroy(); } catch {}
      }
    };

    section.addEventListener('pointerdown', () => {
      if (focusZone !== 'markdown' || focusedMdPaneId !== id) {
        setFocusZone('markdown', id, false);
      }
    });

    scroller.addEventListener('scroll', () => onMarkdownPaneScroll(pane), { passive: true });
    mdPanes.set(id, pane);
    return pane;
  }

  function normalizeComparablePath(rawPath) {
    let s = String(rawPath || '').trim();
    if (!s) return '';
    if (s.toLowerCase().startsWith('instabox://')) {
      s = s.replace(/\/+$/, '');
      return s;
    }
    s = s.replace(/\\/g, '/');
    if (s.length > 1 && !(s.length === 3 && /^[a-zA-Z]:\/$/.test(s))) {
      s = s.replace(/\/+$/, '');
    }
    if (/^[a-zA-Z]:/.test(s) || s.startsWith('//wsl')) {
      s = s.toLowerCase();
    }
    return s;
  }

  function refreshSetHomeButtons() {
    const homeNorm = normalizeComparablePath(initCfg.workspaceDir);
    for (const [id, tp] of termPanes.entries()) {
      const btn = tp.setHomeBtnEl;
      if (!btn) continue;
      const isTaskTerm = Boolean(tp.taskMeta || tp.worktreeMeta);
      const isActiveOrIbx =
        (id === focusedTermPaneId || Boolean(tp.instabox)) && !isPaneEffectivelyHidden(tp);
      const termDir = tp.liveCwd || tp.cwd || '';
      const termNorm = normalizeComparablePath(termDir);
      const shouldShow =
        isActiveOrIbx &&
        !isTaskTerm &&
        Boolean(termNorm) &&
        Boolean(homeNorm) &&
        termNorm !== homeNorm;
      btn.hidden = !shouldShow;
      if (shouldShow) {
        btn.title = `Establecer "${formatHomeDisplayPath(termDir)}" como nuevo Home de Markdown`;
      }
    }
  }

  function updateTerminalLiveCwd(pane, nextCwd, meta = {}) {
    const cleaned = String(nextCwd || '').trim();
    if (!cleaned || !pane) return;
    const prevNorm = normalizeComparablePath(pane.liveCwd || pane.cwd);
    const nextNorm = normalizeComparablePath(cleaned);
    const prevBox = pane.instabox || null;
    pane.liveCwd = cleaned;
    pane.explicitCwd = true;
    if (!pane.dedicatedInstabox) {
      pane.cwd = cleaned;
    }

    const parsedIbx = parseInstaboxUri(cleaned);
    if (!parsedIbx) {
      pane.localCwd = cleaned;
    }
    const nextBox = meta.instabox !== undefined ? meta.instabox : parsedIbx?.boxName || null;
    const nextRemote = meta.remotePath !== undefined ? meta.remotePath : parsedIbx?.remotePath || '';
    pane.instabox = nextBox || null;
    pane.remoteCwd = nextRemote || '';

    if (prevBox !== pane.instabox) {
      pane.hasCustomOscTitle = false;
      if (pane.instabox && !pane.dedicatedInstabox && !workspaceRestoring) {
        showToast(`Conectado a Instabox: ☁ ${pane.instabox}`);
      }
    }

    if (pane.ibxBadgeEl) {
      if (pane.instabox) {
        pane.ibxBadgeEl.textContent = `☁ ${pane.instabox}`;
        pane.ibxBadgeEl.title = `Sesión remota en Instabox "${pane.instabox}" (${pane.remoteCwd || '~'})`;
        pane.ibxBadgeEl.hidden = false;
      } else {
        pane.ibxBadgeEl.hidden = true;
      }
    }
    syncWslTopbarLabel();

    if (!pane.taskMeta && !pane.worktreeMeta && !pane.hasCustomOscTitle && pane.titleEl) {
      if (pane.instabox) {
        const shortRemote =
          pane.remoteCwd === '~' || pane.remoteCwd === '/'
            ? pane.remoteCwd
            : (pane.remoteCwd || '').split('/').filter(Boolean).pop() || '~';
        pane.titleEl.textContent = `${pane.instabox} (${shortRemote})`;
      } else {
        const fallbackLeaf = wslState.available || initCfg.platform === 'windows' ? 'wsl' : '~';
        const shortDir = cleaned.split(/[/\\]/).filter(Boolean).pop() || fallbackLeaf;
        pane.titleEl.textContent = `${defaultLocalTermPrefix()} (${shortDir})`;
      }
    }
    refreshSetHomeButtons();
    renderWorkspaceTabBar();
    if (prevNorm !== nextNorm) {
      scheduleSaveWorkspaceState();
    }
  }

  function expandRemotePromptPathJs(rawDir, shellUser) {
    const d = String(rawDir || '').trim();
    const baseHome = shellUser === 'root' ? '/root' : '/data/home';
    if (!d || d === '~') return baseHome;
    if (d.startsWith('~/')) return `${baseHome}/${d.slice(2)}`;
    if (d.startsWith('/')) return d;
    return baseHome;
  }

  function scanXtermBufferForInstabox(pane, ws) {
    if (!pane || pane.dedicatedInstabox || !pane.term?.buffer?.active) return;
    const buf = pane.term.buffer.active;
    const maxRow = Math.min(buf.length - 1, (buf.baseY || 0) + (buf.cursorY || 0));
    const minRow = Math.max(0, maxRow - 40);
    const localHostLow = String(initCfg.localHostname || '').trim().toLowerCase();

    for (let r = maxRow; r >= minRow; r--) {
      const lineObj = buf.getLine(r);
      if (!lineObj) continue;
      const line = lineObj.translateToString(true).trim();
      if (!line) continue;

      if (/^Connection to .+ closed\.$/i.test(line) || /^PS [A-Za-z]:\\/.test(line)) {
        return;
      }

      // 1. Oh-My-Zsh Powerline / agnoster (`user@instabox-debian  ~/code/mdv `)
      if (line.includes('\ue0b0')) {
        const segs = line.split('\ue0b0').map((s) => s.trim());
        const m = segs[0]?.replace(/^[➜❯•\s]+/, '').match(/^([A-Za-z0-9_.-]+)@([A-Za-z0-9_.-]+)$/);
        if (m) {
          const [, user, host] = m;
          const hostLow = host.toLowerCase();
          if (hostLow.startsWith('instabox-') && hostLow.length > 9 && hostLow !== localHostLow) {
            const boxName = host.slice(9);
            const rawDir = segs[1] && (segs[1] === '~' || segs[1].startsWith('~/') || segs[1].startsWith('/')) ? segs[1] : '~';
            const remoteDir = expandRemotePromptPathJs(rawDir, user);
            const uri = `instabox://${boxName}${remoteDir}`;
            if (normalizeComparablePath(pane.liveCwd) !== normalizeComparablePath(uri)) {
              updateTerminalLiveCwd(pane, uri, { instabox: boxName, remotePath: remoteDir });
              if (ws && ws.readyState === WebSocket.OPEN) {
                ws.send(JSON.stringify({ type: 'sync_cwd', cwd: uri }));
              }
            }
          }
          return;
        }
      }

      // 2. Classic `user@instabox-debian:~/code/mdv$` / `#` / `%`
      const classicMatch = line.match(/^(?:\([^)]+\))?([A-Za-z0-9_.-]+)@([A-Za-z0-9_.-]+):\s*(~(?:\/[^\s$#%❯]*)?|\/[^\s$#%❯]*)\s*[$#%❯]\s*$/);
      if (classicMatch) {
        const [, user, host, rawDir] = classicMatch;
        const hostLow = host.toLowerCase();
        if (hostLow.startsWith('instabox-') && hostLow.length > 9 && hostLow !== localHostLow) {
          const boxName = host.slice(9);
          const remoteDir = expandRemotePromptPathJs(rawDir, user);
          const uri = `instabox://${boxName}${remoteDir}`;
          if (normalizeComparablePath(pane.liveCwd) !== normalizeComparablePath(uri)) {
            updateTerminalLiveCwd(pane, uri, { instabox: boxName, remotePath: remoteDir });
            if (ws && ws.readyState === WebSocket.OPEN) {
              ws.send(JSON.stringify({ type: 'sync_cwd', cwd: uri }));
            }
          }
        }
        return;
      }
    }
  }

  // =========================================================================
  // PER-TERMINAL TASK ID MENTION DETECTOR & INLINE ASSOCIATION DIALOG
  // =========================================================================
  const EXTRA_NOISE_TASK_PREFIXES = new Set([
    'MAX', 'MIN', 'ERR', 'EXIT', 'CODE', 'PID', 'UID', 'GID', 'CVE', 'PR', 'MR', 'VER', 'API', 'URL', 'CLI'
  ]);
  const verifiedTaskLookupCache = new Map(); // tokenLower -> { task: obj | null, ts: number }
  const taskLookupInFlightByToken = new Map(); // tokenLower -> Promise<obj | null>

  function isLikelyUuidSpan(text, matchIndex, matchLen) {
    const before = text.slice(Math.max(0, matchIndex - 9), matchIndex);
    const after = text.slice(matchIndex + matchLen, matchIndex + matchLen + 14);
    if (/[0-9a-fA-F]{4,}-$/.test(before)) return true;
    if (/^-[0-9a-fA-F]{4,}/.test(after)) return true;
    return false;
  }

  function extractTaskMentionCandidates(rawText) {
    const text = String(rawText || '');
    if (text.length < 3) return [];
    const found = new Map(); // lower -> rawToken

    // 1. Explicit ClickUp task URLs (`https://app.clickup.com/t/...`)
    const urlRe = /clickup\.com\/t\/(?:[0-9]+\/)?([A-Za-z0-9_-]{3,48})/gi;
    let m;
    while ((m = urlRe.exec(text)) !== null) {
      const tok = m[1].replace(/^#+/, '').trim();
      if (tok.length >= 3) {
        found.set(tok.toLowerCase(), tok);
      }
    }

    // 2. Match against already-loaded ClickUp tasks (`customId` or exact `id`)
    const knownTasks = getMergedAllKnownTasks();
    if (knownTasks.length > 0) {
      const lowText = text.toLowerCase();
      for (const t of knownTasks) {
        if (t?.customId) {
          const cid = String(t.customId).trim().replace(/^#/, '');
          const cidLow = cid.toLowerCase();
          if (cid.length >= 3 && lowText.includes(cidLow)) {
            const esc = cid.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
            const boundaryRe = new RegExp(`(?:^|[^A-Za-z0-9_-])#?${esc}(?=$|[^A-Za-z0-9_-])`, 'i');
            if (boundaryRe.test(text)) {
              found.set(cidLow, cid);
            }
          }
        }
        if (t?.id) {
          const tid = String(t.id).trim();
          const tidLow = tid.toLowerCase();
          if (tid.length >= 6 && /[a-z]/i.test(tid) && /\d/.test(tid) && lowText.includes(tidLow)) {
            const esc = tid.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
            const boundaryRe = new RegExp(`(?:^|[^A-Za-z0-9_-])#?${esc}(?=$|[^A-Za-z0-9_-])`, 'i');
            if (boundaryRe.test(text)) {
              found.set(tidLow, tid);
            }
          }
        }
      }
    }

    // 3. Explicit ALL-CAPS ticket codes (`PROJ-123`) or `#86a4xyz12` ClickUp IDs
    const codeRe = /\b([A-Z]{2,10})-(\d{1,7})\b/g;
    while ((m = codeRe.exec(text)) !== null) {
      const prefix = m[1];
      const digits = m[2];
      const full = `${prefix}-${digits}`;
      if (NOISE_TASK_CODE_PREFIXES.has(prefix) || EXTRA_NOISE_TASK_PREFIXES.has(prefix)) continue;
      if (/^[0-9A-F]+$/.test(prefix) && isLikelyUuidSpan(text, m.index, full.length)) continue;
      found.set(full.toLowerCase(), full);
    }

    const hashIdRe = /(?:^|[\s(])#([a-z0-9]{7,12})\b/gi;
    while ((m = hashIdRe.exec(text)) !== null) {
      const hid = m[1];
      // Require both letters and digits and avoid pure hex commit SHAs unless known
      if (/[g-z]/i.test(hid) && /\d/.test(hid)) {
        found.set(hid.toLowerCase(), hid);
      }
    }

    return Array.from(found.values());
  }

  async function resolveVerifiedTaskForMention(rawToken) {
    const clean = String(rawToken || '').trim().replace(/^#+/, '');
    if (!clean) return null;
    const key = clean.toLowerCase();

    const localHit = getMergedAllKnownTasks().find(
      (t) =>
        String(t?.id || '').toLowerCase() === key ||
        String(t?.customId || '').replace(/^#+/, '').toLowerCase() === key
    );
    if (localHit) {
      verifiedTaskLookupCache.set(key, { task: localHit, ts: Date.now() });
      return localHit;
    }

    const cached = verifiedTaskLookupCache.get(key);
    if (cached && Date.now() - cached.ts < 90000) {
      return cached.task;
    }

    const canQueryBackend = Boolean(
      cuState.connected || initCfg.clickup?.connected || initCfg.clickup?.hasSavedToken
    );
    if (!canQueryBackend) return null;

    if (taskLookupInFlightByToken.has(key)) {
      return taskLookupInFlightByToken.get(key);
    }

    const req = (async () => {
      try {
        const params = new URLSearchParams({ q: clean });
        if (cuState.selectedTeamId) params.set('teamId', cuState.selectedTeamId);
        const res = await fetch(`/api/clickup/task-lookup?${params.toString()}`, {
          cache: 'no-store'
        });
        const data = await res.json().catch(() => ({}));
        if (res.ok && data?.found && data?.task?.id) {
          verifiedTaskLookupCache.set(key, { task: data.task, ts: Date.now() });
          return data.task;
        }
        verifiedTaskLookupCache.set(key, { task: null, ts: Date.now() });
        return null;
      } catch {
        return null;
      } finally {
        taskLookupInFlightByToken.delete(key);
      }
    })();

    taskLookupInFlightByToken.set(key, req);
    return req;
  }

  function renderPaneTaskAssociationPrompt(pane, task, matchedToken = '') {
    if (!pane?.taskPromptEl || pane.taskMeta || pane.worktreeMeta || !task?.id) return;
    const tidLow = String(task.id).toLowerCase();
    const cidLow = String(task.customId || '').replace(/^#+/, '').toLowerCase();
    if (
      pane.dismissedTaskKeys?.has(tidLow) ||
      (cidLow && pane.dismissedTaskKeys?.has(cidLow))
    ) {
      return;
    }
    if (pane.pendingTaskOffer?.task?.id === task.id && !pane.taskPromptEl.hidden) {
      return;
    }

    const code = task.customId || `#${task.id}`;
    const safeColor = sanitizeCssColor(task.statusColor);
    const colorAttr = safeColor
      ? ` style="--task-status-color:${escapeHtmlAttr(safeColor)}" data-has-status-color="1"`
      : '';

    pane.pendingTaskOffer = { task, matchedToken };
    pane.taskPromptEl.innerHTML = `
      <div class="mdv-term-task-prompt-head">
        <span class="mdv-term-task-prompt-label">
          <span class="mdv-term-task-prompt-dot"></span>
          <span>¿Asociar esta terminal a la tarea?</span>
        </span>
        <button type="button" class="mdv-term-task-prompt-close" data-pane-assoc-dismiss="${escapeHtmlAttr(pane.id)}" title="Ignorar sugerencia" aria-label="Cerrar">✕</button>
      </div>
      <div class="mdv-term-task-prompt-card">
        <span class="mdv-term-task-badge"${colorAttr}>${escapeHtmlText(code)}</span>
        <span class="mdv-term-task-prompt-name" title="${escapeHtmlAttr(task.name || code)}">${escapeHtmlText(task.name || code)}</span>
        ${task.status ? `<span class="mdv-term-task-prompt-status">${escapeHtmlText(task.status)}</span>` : ''}
      </div>
      <div class="mdv-term-task-prompt-actions">
        <button type="button" class="mdv-pane-btn" data-pane-assoc-dismiss="${escapeHtmlAttr(pane.id)}">No asociar</button>
        <button type="button" class="mdv-pane-btn is-primary-accent" data-pane-assoc-accept="${escapeHtmlAttr(pane.id)}">Asociar</button>
      </div>`;
    pane.taskPromptEl.hidden = false;
  }

  function dismissPaneTaskAssociationPrompt(pane, { remember = true } = {}) {
    if (!pane) return;
    const offer = pane.pendingTaskOffer;
    if (remember && offer?.task) {
      pane.dismissedTaskKeys?.add(String(offer.task.id || '').toLowerCase());
      if (offer.task.customId) {
        pane.dismissedTaskKeys?.add(String(offer.task.customId).replace(/^#+/, '').toLowerCase());
      }
      if (offer.matchedToken) {
        pane.dismissedTaskKeys?.add(String(offer.matchedToken).replace(/^#+/, '').toLowerCase());
      }
    }
    pane.pendingTaskOffer = null;
    if (pane.taskPromptEl) {
      pane.taskPromptEl.hidden = true;
      pane.taskPromptEl.innerHTML = '';
    }
  }

  function pickBestPrimaryPaneForTask(taskId, preferredPaneId = '') {
    if (!taskId) return null;
    if (preferredPaneId) {
      const pref = termPanes.get(preferredPaneId);
      if (pref && pref.taskMeta?.id === taskId && !pref.isHidden && !pref.worktreeMeta) {
        return pref;
      }
    }
    const currentMappedId = taskTerminals.get(taskId) || '';
    let best = null;
    let bestScore = Infinity;

    for (const p of termPanes.values()) {
      if (p.taskMeta?.id !== taskId) continue;
      let tier = 0;
      if (!p.isHidden && !p.worktreeMeta) tier = 0;
      else if (p.isHidden && !p.worktreeMeta) tier = 100;
      else if (!p.isHidden && p.worktreeMeta) tier = 200;
      else tier = 300;

      let tie = 50;
      if (preferredPaneId && p.id === preferredPaneId) tie -= 32;
      if (p.id === focusedTermPaneId && !p.isHidden) tie -= 16;
      if (p.claudeState === 'working' || p.claudeState === 'waiting') tie -= 8;
      if (p.id === currentMappedId) tie -= 4;

      const score = tier + tie;
      if (score < bestScore) {
        bestScore = score;
        best = p;
      }
    }
    return best;
  }

  function findExistingPaneForTask(task) {
    if (!task?.id) return null;
    const mappedId = taskTerminals.get(task.id);
    if (mappedId) {
      const mapped = termPanes.get(mappedId);
      if (mapped) return mapped;
      taskTerminals.delete(task.id);
    }
    const primary = pickBestPrimaryPaneForTask(task.id);
    if (primary) {
      taskTerminals.set(task.id, primary.id);
      return primary;
    }
    const cleanCode = String(task.customId || '').trim().replace(/^#+/, '').toLowerCase();
    for (const p of termPanes.values()) {
      if (p.worktreeMeta?.taskId && p.worktreeMeta.taskId === task.id) {
        taskTerminals.set(task.id, p.id);
        return p;
      }
      if (cleanCode && p.taskMeta?.code) {
        const pCode = String(p.taskMeta.code).trim().replace(/^#+/, '').toLowerCase();
        if (pCode && pCode === cleanCode) {
          taskTerminals.set(task.id, p.id);
          return p;
        }
      }
    }
    return null;
  }

  function findPristineIdleDefaultPane(targetWsl = '') {
    const curTabId = activeWorkspaceTabId || '';
    const tabTerms = Array.from(termPanes.values()).filter(
      (p) => !curTabId || !p.tabId || p.tabId === curTabId
    );
    const tabMds = visibleMdPanes();
    if (tabTerms.length !== 1 || tabMds.length > 0) return null;
    const onlyPane = tabTerms[0];
    if (
      !onlyPane ||
      onlyPane.isHidden ||
      onlyPane.taskMeta ||
      onlyPane.worktreeMeta ||
      onlyPane.dedicatedInstabox ||
      onlyPane.instabox ||
      onlyPane.claudeActive ||
      onlyPane.claudeState !== 'none' ||
      onlyPane.hadUserInput ||
      onlyPane.pendingAutoResumeClaude
    ) {
      return null;
    }
    const sameWsl =
      !targetWsl ||
      !onlyPane.wslDistro ||
      onlyPane.wslDistro.toLowerCase() === String(targetWsl).toLowerCase();
    return sameWsl ? onlyPane : null;
  }

  function reconcilePrimaryTaskTerminal(taskId, { preferredPaneId = '' } = {}) {
    if (!taskId) return false;
    const prevId = taskTerminals.get(taskId) || '';
    const best = pickBestPrimaryPaneForTask(taskId, preferredPaneId);
    if (best) {
      taskTerminals.set(taskId, best.id);
    } else {
      taskTerminals.delete(taskId);
    }
    return (taskTerminals.get(taskId) || '') !== prevId;
  }

  function clearPaneClaudeSessionWatch(pane) {
    if (!pane?.claudeWatchTimers) return;
    for (const tid of pane.claudeWatchTimers) {
      clearTimeout(tid);
    }
    pane.claudeWatchTimers.clear();
  }

  function parseClaudeShellInvocation(rawCmdLine) {
    const line = String(rawCmdLine || '').trim();
    if (!line || line.startsWith('#')) return null;

    // Split shell chains (`cd foo && claude --resume ...`) and inspect from right to left
    const segments = line
      .split(/\s*(?:&&|\|\||;)\s*/)
      .map((s) => s.trim())
      .filter(Boolean);

    for (let sIdx = segments.length - 1; sIdx >= 0; sIdx--) {
      const tokens = [];
      const tokRe = /"([^"\\]*(?:\\.[^"\\]*)*)"|'([^']*)'|(\S+)/g;
      let tm;
      while ((tm = tokRe.exec(segments[sIdx])) !== null) {
        const val =
          tm[1] !== undefined
            ? tm[1].replace(/\\(["\\$`])/g, '$1')
            : tm[2] !== undefined
              ? tm[2]
              : tm[3];
        tokens.push(val);
      }
      if (!tokens.length) continue;

      let idx = 0;
      while (
        idx < tokens.length &&
        (tokens[idx] === 'env' ||
          tokens[idx] === 'command' ||
          tokens[idx] === 'exec' ||
          /^[A-Za-z_][A-Za-z0-9_]*=/.test(tokens[idx]))
      ) {
        idx++;
      }
      if (idx < tokens.length && /^(?:npx|bunx|pnpx)$/i.test(tokens[idx])) {
        idx++;
        while (idx < tokens.length && tokens[idx].startsWith('-')) idx++;
      }
      if (idx >= tokens.length) continue;

      const bin = tokens[idx].replace(/\\/g, '/').split('/').pop().toLowerCase();
      const isClaudeBin =
        bin === 'claude' ||
        bin === 'claude.exe' ||
        bin === 'claude.cmd' ||
        bin === 'claude-code' ||
        tokens[idx].toLowerCase().includes('@anthropic-ai/claude-code');
      if (!isClaudeBin) continue;

      let isNonInteractive = false;
      for (let i = idx + 1; i < tokens.length; i++) {
        const a = tokens[i];
        if (a === '--') break;
        if (
          [
            '-v',
            '--version',
            '-h',
            '--help',
            '-p',
            '--print',
            'mcp',
            'config',
            'update',
            'doctor',
            'install',
            'plugin',
            'auth'
          ].includes(a)
        ) {
          isNonInteractive = true;
          break;
        }
      }
      if (isNonInteractive) return null;

      let isContinue = false;
      let sawResume = false;
      let sessionQuery = '';

      for (let i = idx + 1; i < tokens.length; i++) {
        const arg = tokens[i];
        if (arg === '--') break;
        if (arg === '--resume' || arg === '-r' || arg === '--session-id') {
          sawResume = true;
          const next = tokens[i + 1];
          if (next && !next.startsWith('-')) {
            sessionQuery = next.trim();
            i++;
          }
        } else if (
          arg.startsWith('--resume=') ||
          arg.startsWith('-r=') ||
          arg.startsWith('--session-id=')
        ) {
          sawResume = true;
          const eqVal = arg.slice(arg.indexOf('=') + 1).trim();
          if (eqVal) sessionQuery = eqVal;
        } else if (arg === '--continue' || arg === '-c') {
          isContinue = true;
        }
      }

      if (sessionQuery) {
        return { mode: 'resume_query', sessionQuery };
      }
      if (isContinue) {
        return { mode: 'continue', sessionQuery: '' };
      }
      if (sawResume) {
        return { mode: 'resume_picker', sessionQuery: '' };
      }
      return { mode: 'fresh', sessionQuery: '' };
    }

    return null;
  }

  function collectClaimedClaudeSessionIds({ excludePane = null } = {}) {
    const seenLow = new Set();
    const out = [];
    const addSid = (raw) => {
      const s = String(raw || '').trim();
      if (!s) return;
      const low = s.toLowerCase();
      if (!seenLow.has(low)) {
        seenLow.add(low);
        out.push(s);
      }
    };
    for (const p of termPanes.values()) {
      if (excludePane && p === excludePane) continue;
      if (p.claudeActive || p.claudeState !== 'none' || p.pendingAutoResumeClaude) {
        addSid(p.resumedClaudeSessionId);
        addSid(p.pendingAutoResumeClaude?.sessionId);
      }
    }
    for (const claimed of claimedAutoResumeSessionIds) {
      if (
        excludePane &&
        String(excludePane.resumedClaudeSessionId || '').toLowerCase() ===
          String(claimed || '').toLowerCase()
      ) {
        continue;
      }
      addSid(claimed);
    }
    return out;
  }

  function isClaudeSessionIdClaimedByOtherPane(pane, candidateSid) {
    const clean = String(candidateSid || '').trim().toLowerCase();
    if (!clean) return false;
    for (const p of termPanes.values()) {
      if (p === pane) continue;
      if (!p.claudeActive && p.claudeState === 'none' && !p.pendingAutoResumeClaude) continue;
      const pSid = String(
        p.resumedClaudeSessionId || p.pendingAutoResumeClaude?.sessionId || ''
      )
        .trim()
        .toLowerCase();
      if (pSid && pSid === clean) return true;
    }
    return false;
  }

  function buildKnownTasksForPaneClaudeLookup(pane) {
    if (!pane) return [];
    if (pane.taskMeta?.id && !isNonClickUpItemKey(pane.taskMeta.id)) {
      const code =
        extractCleanTaskCodeForPane(pane) ||
        String(pane.taskMeta.code || '')
          .trim()
          .replace(/^#+/, '');
      return [{ id: String(pane.taskMeta.id), code: code || undefined }];
    }
    if (pane.worktreeMeta?.taskId && !isNonClickUpItemKey(pane.worktreeMeta.taskId)) {
      const wtCode = String(pane.worktreeMeta.code || '')
        .trim()
        .replace(/^#+/, '');
      return [{ id: String(pane.worktreeMeta.taskId), code: wtCode || undefined }];
    }
    return [];
  }

  function notePaneClaudeInvocation(pane, rawCmdLine, { fromAutoResume = false } = {}) {
    if (!pane || pane.dedicatedInstabox) return null;
    const claudeInv = parseClaudeShellInvocation(rawCmdLine);
    if (!claudeInv) return null;

    pane.claudeActive = true;
    pane._backendConfirmedClaudeActive = false;
    pane.claudeAutoResumeGraceUntil = Date.now() + 18000;
    pane.claudeWatchSince = Date.now();
    pane.claudeLaunchMode = claudeInv.mode;

    if (claudeInv.mode === 'resume_query' && claudeInv.sessionQuery) {
      const q = claudeInv.sessionQuery.trim();
      if (/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(q)) {
        pane.resumedClaudeSessionId = q;
      } else {
        if (!fromAutoResume) pane.resumedClaudeSessionId = '';
        resolveClaudeSessionIdForPane(pane, { sessionQuery: q });
        schedulePaneClaudeSessionIdTrack(pane, [900, 2600], { sessionQuery: q });
      }
      if (!pane.taskMeta && !pane.worktreeMeta) {
        resolveAndAssociateClaudeSessionForPane(pane, { sessionQuery: q });
        schedulePaneClaudeSessionProbe(pane, [1200], { sessionQuery: q });
      }
    } else if (claudeInv.mode === 'continue') {
      if (!fromAutoResume) pane.resumedClaudeSessionId = '';
      resolveClaudeSessionIdForPane(pane, { isContinue: true });
      schedulePaneClaudeSessionIdTrack(pane, [900, 2600, 5500], { isContinue: true });
      if (!pane.taskMeta && !pane.worktreeMeta) {
        resolveAndAssociateClaudeSessionForPane(pane, { isContinue: true });
        schedulePaneClaudeSessionProbe(pane, [1200], { isContinue: true });
      }
    } else if (claudeInv.mode === 'resume_picker') {
      if (!fromAutoResume) pane.resumedClaudeSessionId = '';
      schedulePaneClaudeSessionIdTrack(pane, [1000, 2600, 5500, 10000]);
      if (!pane.taskMeta && !pane.worktreeMeta) {
        schedulePaneClaudeSessionProbe(pane, [900, 2400]);
      }
    } else {
      if (!fromAutoResume) pane.resumedClaudeSessionId = '';
      schedulePaneClaudeSessionIdTrack(pane, [900, 2500, 5500, 11000]);
      if (!pane.taskMeta && !pane.worktreeMeta) {
        schedulePaneClaudeSessionProbe(pane, [600, 2200]);
      }
    }

    scheduleSaveWorkspaceState();
    return claudeInv;
  }

  async function resolveAndAssociateClaudeSessionForPane(pane, opts = {}) {
    if (!pane || pane.taskMeta || pane.worktreeMeta) return false;
    if (pane.claudeResolveInFlight) {
      pane.claudeResolveQueuedOpts = { ...(pane.claudeResolveQueuedOpts || {}), ...opts };
      return false;
    }

    pane.claudeResolveInFlight = true;
    try {
      const paneCwd =
        (!pane.instabox && !parseInstaboxUri(pane.liveCwd) && pane.liveCwd) ||
        (!pane.instabox && pane.cwd) ||
        '';
      const paneWsl =
        (!pane.instabox && pane.wslDistro) || resolveCurrentWslDistro() || undefined;
      const knownTasks = getMergedAllKnownTasks()
        .filter((t) => t?.id)
        .slice(0, 160)
        .map((t) => ({
          id: t.id,
          code: resolveStrictTaskCodeForSessions(t)
        }));
      const excludeSessionIds = collectClaimedClaudeSessionIds({ excludePane: pane });

      const res = await fetch('/api/clickup/resolve-claude-session', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          sessionQuery: opts.sessionQuery || undefined,
          isContinue: Boolean(opts.isContinue),
          cwd: paneCwd || undefined,
          wslDistro: paneWsl,
          ptySessionId: pane.id,
          activeSinceMs: opts.activeSinceMs || pane.claudeWatchSince || undefined,
          oscTitle: pane.lastOscTitle || undefined,
          knownTasks,
          excludeSessionIds
        })
      });
      if (!res.ok) return false;
      const data = await res.json().catch(() => null);
      if (!data?.ok) return false;
      if (data.sessionTitle) {
        const cleanedTitle = cleanClaudeTabTitle(data.sessionTitle);
        if (cleanedTitle && pane.claudeSessionTitle !== cleanedTitle) {
          pane.claudeSessionTitle = cleanedTitle;
          renderWorkspaceTabBar();
        }
      }
      if (data.sessionId && !pane.resumedClaudeSessionId) {
        const candSid = String(data.sessionId).trim();
        if (
          candSid &&
          (opts.sessionQuery || !isClaudeSessionIdClaimedByOtherPane(pane, candSid))
        ) {
          pane.resumedClaudeSessionId = candSid;
          scheduleSaveWorkspaceState();
        }
      }
      if (pane.taskMeta || pane.worktreeMeta) return false;

      const resolvedById = new Map();
      const pushTask = (t) => {
        if (!t?.id) return;
        const tidLow = String(t.id).toLowerCase();
        const cidLow = String(t.customId || '').replace(/^#+/, '').toLowerCase();
        if (
          pane.dismissedTaskKeys?.has(tidLow) ||
          (cidLow && pane.dismissedTaskKeys?.has(cidLow))
        ) {
          return;
        }
        if (!resolvedById.has(t.id)) {
          resolvedById.set(t.id, t);
        }
      };

      for (const tid of data.matchedTaskIds || []) {
        const localTask = findClickUpTaskById(tid);
        if (localTask) pushTask(localTask);
      }

      const candidateTokens = Array.isArray(data.candidateTokens)
        ? data.candidateTokens.slice(0, 3)
        : [];
      for (const tok of candidateTokens) {
        const tokLow = String(tok || '').replace(/^#+/, '').toLowerCase();
        if (!tokLow) continue;
        const alreadyCovered = Array.from(resolvedById.values()).some(
          (t) =>
            String(t.id || '').toLowerCase() === tokLow ||
            String(t.customId || '').replace(/^#+/, '').toLowerCase() === tokLow
        );
        if (alreadyCovered) continue;
        const lookedUp = await resolveVerifiedTaskForMention(tok);
        if (lookedUp) pushTask(lookedUp);
      }

      if (pane.taskMeta || pane.worktreeMeta) return true;
      const uniqueTasks = Array.from(resolvedById.values());
      if (uniqueTasks.length === 1) {
        if (data.sessionId) {
          pane.resumedClaudeSessionId = data.sessionId;
        }
        clearPaneClaudeSessionWatch(pane);
        associateExistingPaneWithTask(pane, uniqueTasks[0]);
        return true;
      }
      if (uniqueTasks.length > 1) {
        clearPaneClaudeSessionWatch(pane);
        const topTask = uniqueTasks[0];
        renderPaneTaskAssociationPrompt(pane, topTask, topTask.customId || topTask.id);
        return true;
      }
      return false;
    } catch {
      return false;
    } finally {
      pane.claudeResolveInFlight = false;
      const queued = pane.claudeResolveQueuedOpts;
      pane.claudeResolveQueuedOpts = null;
      if (queued && !pane.taskMeta && !pane.worktreeMeta) {
        resolveAndAssociateClaudeSessionForPane(pane, queued);
      }
    }
  }

  function schedulePaneClaudeSessionProbe(pane, delaysMs = [600], opts = {}) {
    if (!pane || pane.taskMeta || pane.worktreeMeta) return;
    if (!pane.claudeWatchTimers) pane.claudeWatchTimers = new Set();
    for (const d of delaysMs) {
      const tid = setTimeout(() => {
        pane.claudeWatchTimers?.delete(tid);
        if (!pane.taskMeta && !pane.worktreeMeta) {
          resolveAndAssociateClaudeSessionForPane(pane, opts);
        }
      }, d);
      pane.claudeWatchTimers.add(tid);
    }
  }

  function associateExistingPaneWithTask(pane, task) {
    if (!pane || !task?.id || pane.taskMeta || pane.worktreeMeta) return;
    dismissPaneTaskAssociationPrompt(pane, { remember: false });
    clearPaneClaudeSessionWatch(pane);

    const code = task.customId || `#${task.id}`;
    pane.taskMeta = {
      id: task.id,
      code,
      name: task.name || code,
      url: task.url || '',
      status: task.status || '',
      statusColor: task.statusColor || ''
    };
    pane.syncTaskMeta?.(pane.taskMeta);
    pane.section.setAttribute('data-task-id', task.id);

    const barLeft = pane.section.querySelector('.mdv-pane-bar-left');
    const barRight = pane.section.querySelector('.mdv-pane-bar-right');
    if (barLeft) {
      const existingBadge = barLeft.querySelector('[data-pane-task-badge]');
      if (!existingBadge) {
        const glyph = barLeft.querySelector('.mdv-term-glyph');
        const badgeSpan = document.createElement('span');
        badgeSpan.className = 'mdv-term-task-badge is-clickable';
        badgeSpan.setAttribute('data-pane-task-badge', pane.id);
        badgeSpan.textContent = code;
        if (glyph) {
          glyph.replaceWith(badgeSpan);
        } else {
          barLeft.insertBefore(badgeSpan, pane.titleEl || barLeft.firstChild);
        }
      }
    }
    if (pane.titleEl) {
      pane.titleEl.textContent = task.name || code;
    }
    if (pane.setHomeBtnEl) {
      pane.setHomeBtnEl.hidden = true;
    }
    if (barRight) {
      if (!pane.wtSlotEl) {
        const wtSpan = document.createElement('span');
        wtSpan.className = 'mdv-pane-wt-slot';
        wtSpan.setAttribute('data-pane-wt-slot', '');
        wtSpan.hidden = true;
        barRight.insertBefore(wtSpan, pane.zoomBtnEl || barRight.firstChild);
        pane.wtSlotEl = wtSpan;
      }
      if (!barRight.querySelector('[data-pane-hide]')) {
        const hideBtn = document.createElement('button');
        hideBtn.type = 'button';
        hideBtn.className = 'mdv-pane-btn';
        hideBtn.setAttribute('data-pane-hide', pane.id);
        hideBtn.title = 'Ocultar terminal en 2° plano (toggle)';
        hideBtn.textContent = '—';
        barRight.insertBefore(hideBtn, pane.zoomBtnEl || barRight.firstChild);
      }
    }
    applyPaneTaskBadgeColor(pane);

    cuState.pinnedTasks.set(task.id, task);
    reconcilePrimaryTaskTerminal(task.id, {
      preferredPaneId: pane.isHidden ? '' : pane.id
    });

    refreshSetHomeButtons();
    renderWorkspaceTabBar();
    syncTaskCardAfterTermChange(task.id);
    syncFocusedTerminalTaskHighlight({ scrollCard: false });
    scheduleRefreshTaskWorktrees(25, { force: true });
    fetchGitHubPrsForTasks([task], { refresh: false });
    fetchTaskClaudeSessions([task]);
    scheduleSaveWorkspaceState();
    showToast(`Terminal asociada a ${code}`);
  }

  async function inspectTextForPaneTaskMention(pane, text, { fromUserInput = false } = {}) {
    if (!pane || pane.taskMeta || pane.worktreeMeta || pane.isHidden) return;
    if (pane.pendingTaskOffer && pane.taskPromptEl && !pane.taskPromptEl.hidden) return;

    const candidates = extractTaskMentionCandidates(text);
    if (!candidates.length) return;
    // Ignore bulk listings in terminal output (e.g. `git branch -a`, `git log`, task tables)
    if (!fromUserInput && candidates.length > 2) return;

    for (const rawCand of candidates.slice(0, 2)) {
      const candKey = rawCand.replace(/^#+/, '').toLowerCase();
      if (pane.dismissedTaskKeys?.has(candKey)) continue;
      const task = await resolveVerifiedTaskForMention(rawCand);
      if (!task || pane.taskMeta || pane.worktreeMeta) continue;
      const tidKey = String(task.id || '').toLowerCase();
      if (pane.dismissedTaskKeys?.has(tidKey)) continue;
      renderPaneTaskAssociationPrompt(pane, task, rawCand);
      return;
    }
  }

  function scanXtermBufferForTaskMention(pane) {
    if (!pane || pane.taskMeta || pane.worktreeMeta || pane.isHidden || !pane.term?.buffer?.active) {
      return;
    }
    if (pane.pendingTaskOffer && pane.taskPromptEl && !pane.taskPromptEl.hidden) return;
    const buf = pane.term.buffer.active;
    const maxRow = Math.min(buf.length - 1, (buf.baseY || 0) + (buf.cursorY || 0));
    const minRow = Math.max(0, maxRow - 10);
    const recentLines = [];
    for (let r = minRow; r <= maxRow; r++) {
      const lineObj = buf.getLine(r);
      if (!lineObj) continue;
      const s = lineObj.translateToString(true).trim();
      if (s) recentLines.push(s);
    }
    if (!recentLines.length) return;
    inspectTextForPaneTaskMention(pane, recentLines.join('\n'), { fromUserInput: false });
  }

  async function setWorkspaceHome(newHomeDir) {
    const targetDir = String(newHomeDir || '').trim();
    if (!targetDir) return;
    closeHomeMenu({ restoreTerminalFocus: false });
    const parsedReqIbx = parseInstaboxUri(targetDir);
    if (parsedReqIbx) {
      showToast(`Conectando Home a ☁ ${parsedReqIbx.boxName}...`);
    }
    try {
      const res = await fetch('/api/workspace-home', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ path: targetDir })
      });
      if (!res.ok) {
        const errData = await res.json().catch(() => ({}));
        showToast(errData.error || 'No se pudo cambiar el directorio Home');
        return;
      }
      const data = await res.json();
      initCfg.workspaceDir = data.workspaceDir || targetDir;
      initCfg.workspaceName = data.workspaceName || targetDir.split(/[/\\]/).filter(Boolean).pop() || 'mdv';
      initCfg.isRemoteHome = Boolean(data.isRemote);
      initCfg.homeBoxName = data.boxName || null;
      if (Array.isArray(data.recentHomes)) {
        initCfg.recentHomes = data.recentHomes;
      }
      if (data.boxName) {
        expandedShortcutBox = data.boxName;
      }

      if (homeCloudIconEl) {
        homeCloudIconEl.hidden = !initCfg.isRemoteHome;
      }
      if (workspaceCrumbEl) {
        workspaceCrumbEl.textContent = initCfg.workspaceName;
        workspaceCrumbEl.title = formatHomeDisplayPath(initCfg.workspaceDir);
      }
      if (explorerWorkspaceTitleEl) {
        explorerWorkspaceTitleEl.textContent = initCfg.workspaceName;
        explorerWorkspaceTitleEl.title = formatHomeDisplayPath(initCfg.workspaceDir);
      }

      // Collapse any extra secondary Markdown split panes from the previous Home
      if (mdPanes.size > 1) {
        const keepId = focusedMdPaneId && mdPanes.has(focusedMdPaneId) ? focusedMdPaneId : Array.from(mdPanes.keys())[0];
        for (const pid of Array.from(mdPanes.keys())) {
          if (pid !== keepId) {
            closeMarkdownPane(pid);
          }
        }
      }

      const mp = activeMdPane();
      if (mp) {
        mp.filePath = data.filePath || '';
        mp.relPath = data.relPath || data.fileName || 'Sin .md';
        mp.toc = data.toc || [];
        mp.article.innerHTML = data.html || '';
        if (mp.titleEl) mp.titleEl.textContent = mp.relPath;
        mp.scroller.scrollTop = 0;

        if (totalFilesEl && typeof data.totalFiles === 'number') {
          totalFilesEl.textContent = String(data.totalFiles);
        }
        if (typeof data.totalFiles === 'number' && data.totalFiles >= 1 && document.body.classList.contains('hide-files')) {
          document.body.classList.remove('hide-files');
          btnFiles?.classList.add('is-active');
          localStorage.setItem('mdv-hide-files', '0');
        }
        if (typeof data.treeHtml === 'string' && fileListEl) {
          resetTreeSearchSnapshot();
          fileListEl.innerHTML = data.treeHtml;
          if (fileFilterEl?.value) {
            fileFilterEl.value = '';
          }
        }

        initCarouselsForPane(mp);
        await renderMermaidDiagrams(mp.article);
        initHorizontalBlockScrollbars(mp.article);
        refreshHeadings(mp);

        if (fileNameEl) fileNameEl.textContent = mp.relPath;
        const nextTitle = data.title || data.fileName || initCfg.workspaceName;
        document.title = `${nextTitle} — mdv`;
        postNativeWin(`title:${document.title}`);
        renderToc(mp.toc);
        if (lastQuery) highlightQuery(lastQuery);
        updateFileTreeMarkers();

        if (mp.filePath) {
          history.replaceState({ file: mp.filePath }, '', `/?file=${encodeURIComponent(mp.filePath)}`);
        } else {
          history.replaceState({}, '', '/');
        }
      }

      refreshSetHomeButtons();
      refreshTaskTerminalWorktrees({ force: true });
      if (ghState.loadedOnce && ghState.connected) {
        loadGitHubOverview({ refresh: true, silent: true });
      }
      requestAnimationFrame(() => fitAllTerminals());
      showToast(`Nuevo Home: ${initCfg.isRemoteHome ? '☁ ' : ''}${initCfg.workspaceName}`);
    } catch {
      showToast('Error de red al cambiar Home');
    }
  }

  function extractWslDistroFromUncPath(p) {
    const m = String(p || '')
      .replace(/\//g, '\\')
      .match(/^\\\\wsl(?:\.localhost|\$)\\([^\\]+)(?:\\|$)/i);
    return m ? m[1] : '';
  }

  function resolvePreferredCwd() {
    if (initCfg.workspaceDir && !parseInstaboxUri(initCfg.workspaceDir)) {
      return initCfg.workspaceDir;
    }
    return initCfg.localLaunchDir || '';
  }

  function resolveHomeSpawnSpec() {
    const homeRaw = String(initCfg.workspaceDir || '').trim();
    const parsedIbx = parseInstaboxUri(homeRaw);
    if (parsedIbx) {
      return {
        cwd: homeRaw,
        explicitCwd: true,
        wslDistro: '',
        dedicatedInstabox: true,
        instabox: parsedIbx.boxName,
        remoteCwd: parsedIbx.remotePath || '~'
      };
    }
    const cwd = homeRaw || initCfg.localLaunchDir || '';
    const uncDistro = extractWslDistroFromUncPath(cwd);
    const wslDistro =
      (uncDistro && (findInstalledWslDistro(uncDistro)?.name || uncDistro)) ||
      resolveCurrentWslDistro() ||
      '';
    return {
      cwd,
      explicitCwd: Boolean(cwd),
      wslDistro,
      dedicatedInstabox: false,
      instabox: null,
      remoteCwd: ''
    };
  }

  function resolveExternalSpawnSpec({
    cwd = '',
    wslDistro = '',
    instabox = '',
    remoteCwd = ''
  } = {}) {
    const rawDir = String(cwd || '').trim();
    const parsedIbx = parseInstaboxUri(rawDir);
    const effIbx = String(instabox || parsedIbx?.boxName || '').trim();
    if (effIbx) {
      const effRemote = String(remoteCwd || parsedIbx?.remotePath || '~').trim() || '~';
      return {
        cwd: rawDir || `instabox://${effIbx}/${effRemote.replace(/^\/+/, '')}`,
        explicitCwd: true,
        wslDistro: '',
        dedicatedInstabox: true,
        instabox: effIbx,
        remoteCwd: effRemote
      };
    }
    if (!rawDir) {
      return resolveHomeSpawnSpec();
    }
    const uncDistro = extractWslDistroFromUncPath(rawDir);
    const effWsl =
      String(wslDistro || '').trim() ||
      (uncDistro && (findInstalledWslDistro(uncDistro)?.name || uncDistro)) ||
      resolveCurrentWslDistro() ||
      '';
    return {
      cwd: rawDir,
      explicitCwd: true,
      wslDistro: effWsl,
      dedicatedInstabox: false,
      instabox: null,
      remoteCwd: ''
    };
  }

  const utf8Encoder = new TextEncoder();
  const ASCII_SINGLE_BUF = new ArrayBuffer(128);
  const ASCII_SINGLE_U8 = new Uint8Array(ASCII_SINGLE_BUF);
  const ASCII_BYTE_VIEWS = new Array(128);
  for (let i = 0; i < 128; i++) {
    ASCII_SINGLE_U8[i] = i;
    ASCII_BYTE_VIEWS[i] = new Uint8Array(ASCII_SINGLE_BUF, i, 1);
  }
  const COMMON_ESC_SEQ_BYTES = new Map(
    [
      '\x1b[A', '\x1b[B', '\x1b[C', '\x1b[D',
      '\x1bOA', '\x1bOB', '\x1bOC', '\x1bOD',
      '\x1b[H', '\x1b[F', '\x1b[3~', '\x1b[Z',
      '\x1bh', '\x1bj', '\x1bk', '\x1bl',
      '\x1bb', '\x1bf', '\x1bd', '\x1b\x7f'
    ].map((seq) => [seq, utf8Encoder.encode(seq)])
  );
  function encodePtyInputFast(str) {
    if (str.length === 1) {
      const code = str.charCodeAt(0);
      if (code < 128) return ASCII_BYTE_VIEWS[code];
    } else if (str.length <= 6) {
      const hit = COMMON_ESC_SEQ_BYTES.get(str);
      if (hit !== undefined) return hit;
    }
    return utf8Encoder.encode(str);
  }
  let isDraggingSplit = false;

  // =========================================================================
  // GPU-ACCELERATED HTML5 2D CANVAS RENDERER + GLYPH SPRITE ATLAS FOR XTERM 5
  // Replaces xterm 5's slow DomRenderer (<span> per cell + offsetWidth reflows)
  // =========================================================================
  function attachFastCanvasRenderer(term) {
    const core = term?._core;
    if (!core || !core._renderService || !core.screenElement) return null;

    const bufferService = core._bufferService || core.bufferService;
    const charSizeService = core._charSizeService || core.charSizeService;
    const optionsService = core.optionsService || core._optionsService;
    const coreService = core.coreService || core._coreService;
    const browserService = core._coreBrowserService || core.coreBrowserService;
    const themeService = core._themeService || core.themeService;
    if (!bufferService || !charSizeService || !optionsService || !themeService) return null;

    const screenEl = core.screenElement;
    const canvas = document.createElement('canvas');
    canvas.className = 'mdv-fast-canvas';
    canvas.setAttribute('aria-hidden', 'true');
    const ctx = canvas.getContext('2d', { alpha: false, desynchronized: false });
    if (!ctx) return null;

    // Opaque 1024x1024 Glyph Sprite Atlas (4.2 MB instead of 16.8 MB per visible terminal,
    // shrinking to 1x1 when hidden/parked so Chromium/WebView2 never hits 2D Canvas VRAM OOM!)
    const ATLAS_SIZE = 1024;
    const atlasCanvas = document.createElement('canvas');
    atlasCanvas.width = ATLAS_SIZE;
    atlasCanvas.height = ATLAS_SIZE;
    const atlasCtx = atlasCanvas.getContext('2d', { alpha: false });
    let glyphMap = new Map();
    let atlasX = 0;
    let atlasY = 0;
    let atlasRowH = 0;
    let lastAtlasFont = '';

    const CellDataCtor = bufferService.buffer?._nullCell?.constructor;
    const workCell = CellDataCtor ? new CellDataCtor() : null;
    if (!workCell || !atlasCtx) return null;

    const redrawListeners = new Set();
    const fireRedraw = (start, end) => {
      const rows = bufferService.rows;
      if (rows <= 0) return;
      const s = Math.max(0, Math.min(rows - 1, start));
      const e = Math.max(s, Math.min(rows - 1, end));
      for (const fn of redrawListeners) {
        try { fn({ start: s, end: e }); } catch {}
      }
    };

    const dimensions = {
      device: {
        char: { width: 9, height: 18, left: 0, top: 0 },
        cell: { width: 9, height: 18 },
        canvas: { width: 800, height: 450 }
      },
      css: {
        canvas: { width: 800, height: 450 },
        cell: { width: 9, height: 18 }
      }
    };

    let fontNormal = '';
    let fontBold = '';
    let fontItalic = '';
    let fontBoldItalic = '';
    let textBaselineOffset = 14;
    let selStart = null;
    let selEnd = null;
    let selColMode = false;
    let hoverLinkRange = null;
    let searchRows = new Map(); // bufRow -> [{ c0, c1, active }]
    let lastCursorVpRow = -1;
    let lastCursorCol = -1;
    let blinkTimer = null;
    let blinkVisible = true;
    let isDisposed = false;
    let lastFontMetricsKey = '';
    let lastMeasuredDpr = 0;
    let cachedDevCharW = 9;
    let cachedDevCharH = 18;
    let lastAppliedCssW = -1;
    let lastAppliedCssH = -1;

    const resolveDpr = () => window.devicePixelRatio || browserService?.dpr || 1;

    const clearAtlas = () => {
      glyphMap.clear();
      atlasX = 0;
      atlasY = 0;
      atlasRowH = 0;
      lastAtlasFont = '';
    };

    const syncFontMetrics = () => {
      const dpr = resolveDpr();
      const opts = optionsService.rawOptions;
      const fontPx = Math.max(5, +((opts.fontSize || 14.67) * dpr).toFixed(2));
      const fam = opts.fontFamily || 'monospace';
      const wNorm = opts.fontWeight || 'normal';
      const wBold = opts.fontWeightBold || 'bold';
      const letterSp = Math.round((opts.letterSpacing || 0) * dpr);
      const lineH = opts.lineHeight || 1;
      const metricsKey = `${dpr}|${fontPx}|${fam}|${wNorm}|${wBold}|${letterSp}|${lineH}`;
      if (metricsKey === lastFontMetricsKey) {
        return false;
      }
      lastFontMetricsKey = metricsKey;
      lastMeasuredDpr = dpr;

      fontNormal = `${wNorm} ${fontPx}px ${fam}`;
      fontBold = `${wBold} ${fontPx}px ${fam}`;
      fontItalic = `italic ${wNorm} ${fontPx}px ${fam}`;
      fontBoldItalic = `italic ${wBold} ${fontPx}px ${fam}`;

      atlasCtx.font = fontNormal;
      atlasCtx.textBaseline = 'alphabetic';
      const mW = atlasCtx.measureText('W');
      const measuredDevW = mW.width > 1 ? mW.width : (charSizeService.width || 8.5) * dpr;
      const measuredDevH =
        typeof mW.fontBoundingBoxAscent === 'number' &&
        typeof mW.fontBoundingBoxDescent === 'number' &&
        mW.fontBoundingBoxAscent > 0
          ? mW.fontBoundingBoxAscent + mW.fontBoundingBoxDescent
          : (charSizeService.height || (opts.fontSize || 14.67) * 1.18) * dpr;

      cachedDevCharW = Math.max(1, Math.round(measuredDevW));
      cachedDevCharH = Math.max(1, Math.round(measuredDevH));
      const devCellH = Math.max(1, Math.floor(cachedDevCharH * lineH));

      const mM = atlasCtx.measureText('M');
      if (
        typeof mM.fontBoundingBoxAscent === 'number' &&
        typeof mM.fontBoundingBoxDescent === 'number' &&
        mM.fontBoundingBoxAscent > 0
      ) {
        const total = mM.fontBoundingBoxAscent + mM.fontBoundingBoxDescent;
        textBaselineOffset = Math.round((devCellH - total) / 2 + mM.fontBoundingBoxAscent);
      } else {
        const asc = mM.actualBoundingBoxAscent || fontPx * 0.78;
        const desc = mM.actualBoundingBoxDescent || fontPx * 0.22;
        textBaselineOffset = Math.round((devCellH - (asc + desc)) / 2 + asc);
      }
      clearAtlas();
      return true;
    };

    const updateDimensions = (repaintOnClear = true) => {
      if (atlasCanvas.width !== ATLAS_SIZE || atlasCanvas.height !== ATLAS_SIZE) {
        atlasCanvas.width = ATLAS_SIZE;
        atlasCanvas.height = ATLAS_SIZE;
        clearAtlas();
      }
      syncFontMetrics();
      const dpr = lastMeasuredDpr || resolveDpr();
      const opts = optionsService.rawOptions;
      const cols = Math.max(1, bufferService.cols || 80);
      const rows = Math.max(1, bufferService.rows || 24);
      const devCharW = cachedDevCharW;
      const devCharH = cachedDevCharH;
      const letterSp = Math.round((opts.letterSpacing || 0) * dpr);
      const devCellW = Math.max(1, devCharW + letterSp);
      const devCellH = Math.max(1, Math.floor(devCharH * (opts.lineHeight || 1)));

      dimensions.device.char.width = devCharW;
      dimensions.device.char.height = devCharH;
      dimensions.device.char.left = Math.floor(letterSp / 2);
      dimensions.device.char.top = Math.round((devCellH - devCharH) / 2);
      dimensions.device.cell.width = devCellW;
      dimensions.device.cell.height = devCellH;
      dimensions.device.canvas.width = devCellW * cols;
      dimensions.device.canvas.height = devCellH * rows;

      const cssW = Math.round(dimensions.device.canvas.width / dpr);
      const cssH = Math.round(dimensions.device.canvas.height / dpr);
      dimensions.css.canvas.width = cssW;
      dimensions.css.canvas.height = cssH;
      dimensions.css.cell.width = cssW / cols;
      dimensions.css.cell.height = cssH / rows;

      let canvasCleared = false;
      if (canvas.width !== dimensions.device.canvas.width || canvas.height !== dimensions.device.canvas.height) {
        canvas.width = dimensions.device.canvas.width;
        canvas.height = dimensions.device.canvas.height;
        ctx.imageSmoothingEnabled = false;
        canvasCleared = true;
      }
      if (cssW !== lastAppliedCssW || cssH !== lastAppliedCssH) {
        lastAppliedCssW = cssW;
        lastAppliedCssH = cssH;
        const wPx = `${cssW}px`;
        const hPx = `${cssH}px`;
        canvas.style.width = wPx;
        canvas.style.height = hPx;
        screenEl.style.width = wPx;
        screenEl.style.height = hPx;
      }

      if (repaintOnClear && canvasCleared && bufferService.rows > 0) {
        renderRows(0, bufferService.rows - 1);
      }
      return canvasCleared;
    };

    const rgbHexCache = new Map();
    const rgbIntToCss = (rgb) => {
      let css = rgbHexCache.get(rgb);
      if (css === undefined) {
        if (rgbHexCache.size > 8192) rgbHexCache.clear();
        css = `#${(rgb >>> 0).toString(16).padStart(6, '0')}`;
        rgbHexCache.set(rgb, css);
      }
      return css;
    };

    // Crisp pixel-exact custom box drawing & block elements (seamless borders at any lineHeight)
    const drawCustomBoxOrBlock = (gCtx, ch, ox, oy, w, h, fgCss) => {
      const code = ch.charCodeAt(0);
      if (code < 0x2500 || code > 0x259f) return false;
      gCtx.fillStyle = fgCss;
      const lw = Math.max(1, Math.round(w / 8));
      const hw = Math.max(2, Math.round(w / 4.5));
      const cx = ox + Math.floor(w / 2);
      const cy = oy + Math.floor(h / 2);
      const lx = cx - Math.floor(lw / 2);
      const ly = cy - Math.floor(lw / 2);

      // Block elements U+2580..U+259F
      if (code === 0x2588) { gCtx.fillRect(ox, oy, w, h); return true; } // █
      if (code === 0x2580) { gCtx.fillRect(ox, oy, w, Math.ceil(h / 2)); return true; } // ▀
      if (code === 0x2584) { const hh = Math.floor(h / 2); gCtx.fillRect(ox, oy + hh, w, h - hh); return true; } // ▄
      if (code === 0x258c) { gCtx.fillRect(ox, oy, Math.ceil(w / 2), h); return true; } // ▌
      if (code === 0x2590) { const hw2 = Math.floor(w / 2); gCtx.fillRect(ox + hw2, oy, w - hw2, h); return true; } // ▐
      if (code >= 0x2581 && code <= 0x2587) {
        const frac = (code - 0x2580) / 8;
        const bh = Math.max(1, Math.round(h * frac));
        gCtx.fillRect(ox, oy + h - bh, w, bh);
        return true;
      }
      if (code === 0x2591 || code === 0x2592 || code === 0x2593) {
        gCtx.save();
        gCtx.globalAlpha = code === 0x2591 ? 0.25 : code === 0x2592 ? 0.5 : 0.75;
        gCtx.fillRect(ox, oy, w, h);
        gCtx.restore();
        return true;
      }

      // Common light/heavy/rounded box-drawing lines used by Claude Code, Neovim, tmux, lazygit
      switch (code) {
        case 0x2500: gCtx.fillRect(ox, ly, w, lw); return true; // ─
        case 0x2501: gCtx.fillRect(ox, cy - Math.floor(hw / 2), w, hw); return true; // ━
        case 0x2502: gCtx.fillRect(lx, oy, lw, h); return true; // │
        case 0x2503: gCtx.fillRect(cx - Math.floor(hw / 2), oy, hw, h); return true; // ┃
        case 0x250c: case 0x256d: // ┌ ╭
          gCtx.fillRect(lx, ly, w - (lx - ox), lw);
          gCtx.fillRect(lx, ly, lw, h - (ly - oy));
          return true;
        case 0x2510: case 0x256e: // ┐ ╮
          gCtx.fillRect(ox, ly, lx - ox + lw, lw);
          gCtx.fillRect(lx, ly, lw, h - (ly - oy));
          return true;
        case 0x2514: case 0x2570: // └ ╰
          gCtx.fillRect(lx, ly, w - (lx - ox), lw);
          gCtx.fillRect(lx, oy, lw, ly - oy + lw);
          return true;
        case 0x2518: case 0x256f: // ┘ ╯
          gCtx.fillRect(ox, ly, lx - ox + lw, lw);
          gCtx.fillRect(lx, oy, lw, ly - oy + lw);
          return true;
        case 0x251c: // ├
          gCtx.fillRect(lx, oy, lw, h);
          gCtx.fillRect(lx, ly, w - (lx - ox), lw);
          return true;
        case 0x2524: // ┤
          gCtx.fillRect(lx, oy, lw, h);
          gCtx.fillRect(ox, ly, lx - ox + lw, lw);
          return true;
        case 0x252c: // ┬
          gCtx.fillRect(ox, ly, w, lw);
          gCtx.fillRect(lx, ly, lw, h - (ly - oy));
          return true;
        case 0x2534: // ┴
          gCtx.fillRect(ox, ly, w, lw);
          gCtx.fillRect(lx, oy, lw, ly - oy + lw);
          return true;
        case 0x253c: // ┼
          gCtx.fillRect(ox, ly, w, lw);
          gCtx.fillRect(lx, oy, lw, h);
          return true;
        default:
          return false;
      }
    };

    const getOrRasterizeGlyph = (chars, fgCss, bgCss, flags, spanCells) => {
      const key = `${chars}\x01${fgCss}\x01${bgCss}\x01${flags}\x01${spanCells}`;
      let entry = glyphMap.get(key);
      if (entry !== undefined) return entry;

      const cellW = dimensions.device.cell.width;
      const cellH = dimensions.device.cell.height;
      const tileW = cellW * spanCells;
      const tileH = cellH;

      if (tileW > ATLAS_SIZE || tileH > ATLAS_SIZE) return null;
      if (atlasX + tileW > ATLAS_SIZE) {
        atlasX = 0;
        atlasY += atlasRowH + 1;
        atlasRowH = 0;
      }
      if (atlasY + tileH > ATLAS_SIZE) {
        clearAtlas();
      }

      const sx = atlasX;
      const sy = atlasY;
      atlasX += tileW + 1;
      if (tileH > atlasRowH) atlasRowH = tileH;

      atlasCtx.fillStyle = bgCss;
      atlasCtx.fillRect(sx, sy, tileW, tileH);

      const isBold = (flags & 1) !== 0;
      const isItalic = (flags & 2) !== 0;
      const isDim = (flags & 4) !== 0;
      const targetFont = isBold
        ? isItalic ? fontBoldItalic : fontBold
        : isItalic ? fontItalic : fontNormal;

      // Fast-path for standard single-cell non-italic printable ASCII (0x21..0x7E):
      // avoids save()/beginPath()/rect()/clip()/restore() C++ state stack overhead on cache misses!
      if (chars.length === 1 && spanCells === 1 && !isItalic && !isDim) {
        const asciiCode = chars.charCodeAt(0);
        if (asciiCode >= 0x21 && asciiCode <= 0x7e) {
          if (lastAtlasFont !== targetFont) {
            atlasCtx.font = targetFont;
            atlasCtx.textBaseline = 'alphabetic';
            lastAtlasFont = targetFont;
          }
          atlasCtx.fillStyle = fgCss;
          atlasCtx.fillText(chars, sx + dimensions.device.char.left, sy + textBaselineOffset);
          entry = { sx, sy, sw: tileW, sh: tileH };
          glyphMap.set(key, entry);
          return entry;
        }
      }

      atlasCtx.save();
      atlasCtx.beginPath();
      atlasCtx.rect(sx, sy, tileW, tileH);
      atlasCtx.clip();

      if (isDim) atlasCtx.globalAlpha = 0.52;

      const drewCustom =
        chars.length === 1 && spanCells === 1 && drawCustomBoxOrBlock(atlasCtx, chars, sx, sy, tileW, tileH, fgCss);

      if (!drewCustom) {
        atlasCtx.font = targetFont;
        lastAtlasFont = targetFont;
        atlasCtx.fillStyle = fgCss;
        atlasCtx.textBaseline = 'alphabetic';

        const drawX = sx + dimensions.device.char.left;
        const drawY = sy + textBaselineOffset;
        const cp = chars.codePointAt(0) || 0;
        if (cp > 0x25ff && spanCells === 1) {
          const mw = atlasCtx.measureText(chars).width;
          if (mw > tileW * 1.06) {
            const scale = tileW / mw;
            atlasCtx.translate(drawX, drawY);
            atlasCtx.scale(scale, 1);
            atlasCtx.fillText(chars, 0, 0);
            atlasCtx.restore();
            lastAtlasFont = '';
            entry = { sx, sy, sw: tileW, sh: tileH };
            glyphMap.set(key, entry);
            return entry;
          }
        }
        atlasCtx.fillText(chars, drawX, drawY);
      }

      atlasCtx.restore();
      lastAtlasFont = '';
      entry = { sx, sy, sw: tileW, sh: tileH };
      glyphMap.set(key, entry);
      return entry;
    };

    const syncBlinkTimer = () => {
      clearInterval(blinkTimer);
      blinkTimer = null;
      blinkVisible = true;
      const opts = optionsService.rawOptions;
      const shouldBlink = Boolean(
        browserService?.isFocused &&
        (coreService?.decPrivateModes?.cursorBlink ?? opts.cursorBlink) &&
        !coreService?.isCursorHidden
      );
      if (shouldBlink) {
        blinkTimer = setInterval(() => {
          if (isDisposed) return;
          blinkVisible = !blinkVisible;
          const buf = bufferService.buffer;
          const vpRow = buf.ybase + buf.y - buf.ydisp;
          if (vpRow >= 0 && vpRow < bufferService.rows) {
            fireRedraw(vpRow, vpRow);
          }
        }, 530);
      }
    };

    const renderRows = (startRow, endRow) => {
      if (isDisposed) return;
      const buf = bufferService.buffer;
      const cols = bufferService.cols;
      const rows = bufferService.rows;
      if (cols <= 0 || rows <= 0) return;
      if (
        canvas.width !== cols * dimensions.device.cell.width ||
        canvas.height !== rows * dimensions.device.cell.height
      ) {
        updateDimensions(false);
      }
      const cellW = dimensions.device.cell.width;
      const cellH = dimensions.device.cell.height;
      const colors = themeService.colors;
      const opts = optionsService.rawOptions;
      const defaultBg = colors.background.css;
      const defaultFg = colors.foreground.css;
      const selBg = (browserService?.isFocused
        ? colors.selectionBackgroundOpaque
        : colors.selectionInactiveBackgroundOpaque)?.css || 'rgba(122, 162, 247, 0.32)';
      const selFg = colors.selectionForeground?.css || null;
      const boldBright = opts.drawBoldTextInBrightColors !== false;

      const cursorBufRow = buf.ybase + buf.y;
      const cursorCol = Math.min(buf.x, cols - 1);
      const cursorShown = Boolean(!coreService?.isCursorHidden && coreService?.isCursorInitialized);
      const isFocused = Boolean(browserService?.isFocused);
      const curStyle = coreService?.decPrivateModes?.cursorStyle ?? opts.cursorStyle ?? 'block';
      const curInactive = opts.cursorInactiveStyle ?? 'outline';

      // Precompute normalized selection bounds once per renderRows pass instead of per cell
      let hasSelection = false;
      let selC0 = 0;
      let selR0 = 0;
      let selC1 = 0;
      let selR1 = 0;
      if (selStart && selEnd) {
        selC0 = selStart[0];
        selR0 = selStart[1];
        selC1 = selEnd[0];
        selR1 = selEnd[1];
        if (selR0 > selR1 || (selR0 === selR1 && selC0 > selC1)) {
          const tc = selC0; selC0 = selC1; selC1 = tc;
          const tr = selR0; selR0 = selR1; selR1 = tr;
        }
        hasSelection = !(selR0 === selR1 && selC0 === selC1);
      }
      const selMinCol = selColMode ? Math.min(selC0, selC1) : 0;
      const selMaxCol = selColMode ? Math.max(selC0, selC1) : 0;

      const sRow = Math.max(0, startRow ?? 0);
      const eRow = Math.min(rows - 1, endRow ?? rows - 1);
      const rowWidthPx = cols * cellW;
      const ulH = Math.max(1, Math.round(cellH / 16));
      const dpr = lastMeasuredDpr || resolveDpr();
      let curFillStyle = '';
      const setFill = (css) => {
        if (curFillStyle !== css) {
          curFillStyle = css;
          ctx.fillStyle = css;
        }
      };

      for (let vpRow = sRow; vpRow <= eRow; vpRow++) {
        const bufRow = vpRow + buf.ydisp;
        const yPx = vpRow * cellH;
        const line = buf.lines.get(bufRow);

        // Base clear with theme background (1 single GPU fillRect for the entire row)
        setFill(defaultBg);
        ctx.fillRect(0, yPx, rowWidthPx, cellH);
        if (!line) continue;

        const rowHasSelection = hasSelection && bufRow >= selR0 && bufRow <= selR1;
        const rowIsCursorRow = cursorShown && bufRow === cursorBufRow;
        const rowHasLinkHover = Boolean(
          hoverLinkRange && vpRow >= hoverLinkRange.y1 && vpRow <= hoverLinkRange.y2
        );
        const rowSearch = searchRows.size ? searchRows.get(bufRow) : undefined;

        let bgRunColor = '';
        let bgRunStartPx = 0;
        let bgRunEndPx = 0;
        const flushBgRun = () => {
          if (bgRunColor) {
            setFill(bgRunColor);
            ctx.fillRect(bgRunStartPx, yPx, bgRunEndPx - bgRunStartPx, cellH);
            bgRunColor = '';
          }
        };

        for (let col = 0; col < cols; col++) {
          line.loadCell(col, workCell);
          const wCells = workCell.getWidth();
          if (wCells === 0) continue;

          const isCursorCell = rowIsCursorRow && col === cursorCol;
          let bgMode = workCell.getBgColorMode();
          const inv = Boolean(workCell.isInverse());

          // Fast-path for plain default-background blank/space cells (70%+ of typical Vim/code buffers)
          if (!rowHasSelection && !rowSearch && !isCursorCell && !rowHasLinkHover && bgMode === 0 && !inv) {
            const rawChars = workCell.isInvisible() ? '' : workCell.getChars();
            if (
              (!rawChars || rawChars === ' ') &&
              !workCell.isUnderline() &&
              !workCell.isStrikethrough() &&
              !workCell.isOverline()
            ) {
              continue;
            }
          }

          let selected = false;
          if (rowHasSelection) {
            if (selColMode) {
              selected = col >= selMinCol && col < selMaxCol;
            } else if (selR0 === selR1) {
              selected = col >= selC0 && col < selC1;
            } else if (bufRow === selR0) {
              selected = col >= selC0;
            } else if (bufRow === selR1) {
              selected = col < selC1;
            } else {
              selected = true;
            }
          }

          const isBlockCursorActive =
            isCursorCell &&
            ((isFocused && curStyle === 'block' && blinkVisible) || (!isFocused && curInactive === 'block'));

          let fgMode = workCell.getFgColorMode();
          let fgVal = workCell.getFgColor();
          let bgVal = workCell.getBgColor();
          if (inv) {
            const tm = fgMode; fgMode = bgMode; bgMode = tm;
            const tv = fgVal; fgVal = bgVal; bgVal = tv;
          }

          let cellBg = defaultBg;
          if (bgMode === 16777216 || bgMode === 33554432) {
            cellBg = colors.ansi[bgVal]?.css || defaultBg;
          } else if (bgMode === 50331648) {
            cellBg = rgbIntToCss(bgVal);
          } else if (inv) {
            cellBg = defaultFg;
          }

          const isBold = Boolean(workCell.isBold());
          let cellFg = defaultFg;
          if (fgMode === 16777216 || fgMode === 33554432) {
            let idx = fgVal;
            if (isBold && boldBright && idx < 8) idx += 8;
            cellFg = colors.ansi[idx]?.css || defaultFg;
          } else if (fgMode === 50331648) {
            cellFg = rgbIntToCss(fgVal);
          } else if (inv) {
            cellFg = defaultBg;
          }

          if (selected) {
            cellBg = selBg;
            if (selFg) cellFg = selFg;
          }
          if (rowSearch) {
            let sm = 0;
            for (let si = 0; si < rowSearch.length; si++) {
              const r = rowSearch[si];
              if (col >= r.c0 && col <= r.c1) {
                sm = r.active ? 2 : 1;
                if (r.active) break;
              }
            }
            if (sm === 2) {
              cellBg = '#ff9e3b';
              cellFg = '#1a1b26';
            } else if (sm === 1) {
              cellBg = 'rgba(224, 175, 104, 0.55)';
              cellFg = '#ffffff';
            }
          }
          if (isBlockCursorActive) {
            cellBg = colors.cursor?.css || '#7aa2f7';
            cellFg = colors.cursorAccent?.css || defaultBg;
          }

          const xPx = col * cellW;
          const spanW = wCells * cellW;
          const chars = workCell.isInvisible() ? '' : workCell.getChars();

          if (!chars || chars === ' ') {
            if (cellBg !== defaultBg) {
              if (bgRunColor === cellBg && bgRunEndPx === xPx) {
                bgRunEndPx += spanW;
              } else {
                flushBgRun();
                bgRunColor = cellBg;
                bgRunStartPx = xPx;
                bgRunEndPx = xPx + spanW;
              }
            } else if (bgRunColor) {
              flushBgRun();
            }
          } else {
            if (bgRunColor) flushBgRun();
            let flags = 0;
            if (isBold) flags |= 1;
            if (workCell.isItalic()) flags |= 2;
            if (workCell.isDim()) flags |= 4;

            const tile = getOrRasterizeGlyph(chars, cellFg, cellBg, flags, wCells);
            if (tile) {
              ctx.drawImage(atlasCanvas, tile.sx, tile.sy, tile.sw, tile.sh, xPx, yPx, tile.sw, tile.sh);
            }
          }

          // Text decorations (underline / strikethrough / overline / link hover)
          const hasLinkHover =
            rowHasLinkHover &&
            (vpRow > hoverLinkRange.y1 || col >= hoverLinkRange.x1) &&
            (vpRow < hoverLinkRange.y2 || col < hoverLinkRange.x2);

          const hasUnderline = workCell.isUnderline() || hasLinkHover;
          const hasStrike = workCell.isStrikethrough();
          const hasOverline = workCell.isOverline();
          const hasAltCursor = isCursorCell && !isBlockCursorActive;

          if (hasUnderline || hasStrike || hasOverline || hasAltCursor) {
            if (bgRunColor) flushBgRun();
          }

          if (hasUnderline) {
            let ulCss = cellFg;
            if (workCell.isUnderline() && !workCell.isUnderlineColorDefault()) {
              if (workCell.isUnderlineColorRGB()) {
                ulCss = rgbIntToCss(workCell.getUnderlineColor());
              } else {
                ulCss = colors.ansi[workCell.getUnderlineColor()]?.css || cellFg;
              }
            }
            setFill(ulCss);
            ctx.fillRect(xPx, yPx + cellH - ulH - 1, spanW, ulH);
          }
          if (hasStrike) {
            setFill(cellFg);
            ctx.fillRect(xPx, yPx + Math.floor(cellH / 2), spanW, ulH);
          }
          if (hasOverline) {
            setFill(cellFg);
            ctx.fillRect(xPx, yPx, spanW, ulH);
          }

          // Non-block cursors (bar, underline, unfocused outline)
          if (hasAltCursor) {
            const curCss = colors.cursor?.css || '#7aa2f7';
            if (isFocused && blinkVisible) {
              setFill(curCss);
              if (curStyle === 'bar') {
                const bw = Math.max(2, Math.round((opts.cursorWidth || 2) * dpr));
                ctx.fillRect(xPx, yPx, bw, cellH);
              } else if (curStyle === 'underline') {
                const uh = Math.max(2, Math.round(2 * dpr));
                ctx.fillRect(xPx, yPx + cellH - uh, spanW, uh);
              }
            } else if (!isFocused && curInactive && curInactive !== 'none') {
              const lw = Math.max(1, Math.round(dpr));
              if (curInactive === 'outline') {
                ctx.strokeStyle = curCss;
                ctx.lineWidth = lw;
                ctx.strokeRect(xPx + lw / 2, yPx + lw / 2, spanW - lw, cellH - lw);
              } else if (curInactive === 'bar') {
                setFill(curCss);
                ctx.fillRect(xPx, yPx, lw * 2, cellH);
              } else if (curInactive === 'underline') {
                setFill(curCss);
                ctx.fillRect(xPx, yPx + cellH - lw * 2, spanW, lw * 2);
              }
            }
          }
        }
        if (bgRunColor) flushBgRun();
      }

      lastCursorVpRow = cursorBufRow - buf.ydisp;
      lastCursorCol = cursorCol;
    };

    const disposables = [];
    const sub = (ev, fn) => {
      if (typeof ev === 'function') {
        const d = ev(fn);
        if (d?.dispose) disposables.push(d);
      }
    };

    const linkifier = core._linkifier2 || core._linkifier?.value || core._linkifier;
    if (linkifier) {
      sub(linkifier.onShowLinkUnderline, (e) => {
        hoverLinkRange = e;
        fireRedraw(e.y1, e.y2);
      });
      sub(linkifier.onHideLinkUnderline, (e) => {
        hoverLinkRange = null;
        fireRedraw(e.y1, e.y2);
      });
    }
    sub(themeService.onChangeColors, () => {
      clearAtlas();
      fireRedraw(0, bufferService.rows - 1);
    });
    sub(optionsService.onOptionChange, (key) => {
      if (
        key === 'cursorBlink' ||
        key === 'cursorStyle' ||
        key === 'cursorInactiveStyle' ||
        key === 'cursorWidth'
      ) {
        syncBlinkTimer();
        const buf = bufferService.buffer;
        const curVp = buf.ybase + buf.y - buf.ydisp;
        if (curVp >= 0 && curVp < bufferService.rows) {
          renderRows(curVp, curVp);
        }
        return;
      }
      if (
        key === 'fontSize' ||
        key === 'fontFamily' ||
        key === 'fontWeight' ||
        key === 'fontWeightBold' ||
        key === 'letterSpacing' ||
        key === 'lineHeight'
      ) {
        lastFontMetricsKey = '';
      }
      updateDimensions(false);
      syncBlinkTimer();
      if (bufferService.rows > 0) {
        renderRows(0, bufferService.rows - 1);
      }
    });

    // Disable xterm's internal IntersectionObserver pause (`_isPaused`), which frequently stays stuck `true`
    // after moving panes out of `#mdv-term-park`, unzooming `[data-zoomed-pane]`, or restoring a minimized OS window;
    // `mdv` already pauses hidden background terminals explicitly via `pane.isHidden` + `setOutputPaused`!
    const ensureRenderServiceReady = () => {
      const rs = core._renderService;
      if (!rs) return false;
      try { rs._observerDisposable?.clear?.(); } catch {}
      rs._registerIntersectionObserver = () => {};
      rs._handleIntersectionChange = () => {};
      if (rs._isPaused || rs._needsFullRefresh) {
        rs._isPaused = false;
        try { rs._pausedResizeTask?.flush?.(); } catch {}
        rs._needsFullRefresh = false;
        return true;
      }
      return false;
    };

    const onCanvasContextLost = (ev) => {
      try { ev.preventDefault(); } catch {}
      try {
        window.__mdvLogClientError?.(
          'CANVAS_CONTEXT_LOST',
          'Terminal 2D canvas lost GPU context (can cause sad-face icon in Chromium/WebView2)',
          {
            surface: ev?.target === atlasCanvas ? 'atlas' : 'screen',
            canvasW: canvas.width,
            canvasH: canvas.height,
            atlasW: atlasCanvas.width,
            atlasH: atlasCanvas.height,
            glyphs: glyphMap.size,
            cols: bufferService.cols,
            rows: bufferService.rows
          }
        );
      } catch {}
      lastFontMetricsKey = '';
      clearAtlas();
    };
    const onCanvasContextRestored = (ev) => {
      if (isDisposed) return;
      try {
        window.__mdvLogClientError?.(
          'CANVAS_CONTEXT_RESTORED',
          'Terminal 2D canvas GPU context restored and repainted',
          {
            surface: ev?.target === atlasCanvas ? 'atlas' : 'screen',
            cols: bufferService.cols,
            rows: bufferService.rows
          },
          'WARN'
        );
      } catch {}
      ensureRenderServiceReady();
      lastFontMetricsKey = '';
      clearAtlas();
      updateDimensions(false);
      if (bufferService.rows > 0) {
        renderRows(0, bufferService.rows - 1);
      }
    };
    canvas.addEventListener('contextlost', onCanvasContextLost);
    canvas.addEventListener('contextrestored', onCanvasContextRestored);
    atlasCanvas.addEventListener('contextlost', onCanvasContextLost);
    atlasCanvas.addEventListener('contextrestored', onCanvasContextRestored);

    ensureRenderServiceReady();
    updateDimensions(false);
    screenEl.appendChild(canvas);

    const renderer = {
      dimensions,
      onRequestRedraw(listener) {
        redrawListeners.add(listener);
        return { dispose() { redrawListeners.delete(listener); } };
      },
      handleDevicePixelRatioChange() {
        updateDimensions(false);
        if (bufferService.rows > 0) {
          renderRows(0, bufferService.rows - 1);
        }
      },
      handleResize() {
        updateDimensions(false);
        if (bufferService.rows > 0) {
          renderRows(0, bufferService.rows - 1);
        }
      },
      handleCharSizeChanged() {
        updateDimensions(false);
        if (bufferService.rows > 0) {
          renderRows(0, bufferService.rows - 1);
        }
      },
      handleBlur() {
        syncBlinkTimer();
        if (lastCursorVpRow >= 0) fireRedraw(lastCursorVpRow, lastCursorVpRow);
      },
      handleFocus() {
        syncBlinkTimer();
        const vpRow = bufferService.buffer.ybase + bufferService.buffer.y - bufferService.buffer.ydisp;
        if (vpRow >= 0) fireRedraw(vpRow, vpRow);
      },
      setSearchHighlights(matches, activeIdx) {
        const next = new Map();
        if (Array.isArray(matches)) {
          matches.forEach((m, i) => {
            const active = i === activeIdx;
            for (let r = m.start.row; r <= m.end.row; r++) {
              const c0 = r === m.start.row ? m.start.col : 0;
              const c1 = r === m.end.row ? m.end.col : 9999;
              let arr = next.get(r);
              if (!arr) {
                arr = [];
                next.set(r, arr);
              }
              arr.push({ c0, c1, active });
            }
          });
        }
        searchRows = next;
        fireRedraw(0, bufferService.rows - 1);
      },
      handleSelectionChanged(start, end, columnSelectMode) {
        selStart = start || null;
        selEnd = end || null;
        selColMode = Boolean(columnSelectMode);
        fireRedraw(0, bufferService.rows - 1);
      },
      handleCursorMove() {
        if (blinkTimer) {
          blinkVisible = true;
        }
        const buf = bufferService.buffer;
        const curVp = buf.ybase + buf.y - buf.ydisp;
        if (lastCursorVpRow !== curVp || lastCursorCol !== buf.x) {
          if (lastCursorVpRow >= 0 && lastCursorVpRow < bufferService.rows) {
            fireRedraw(lastCursorVpRow, lastCursorVpRow);
          }
          if (curVp >= 0 && curVp < bufferService.rows) {
            fireRedraw(curVp, curVp);
          }
        }
      },
      clearTextureAtlas() {
        lastFontMetricsKey = '';
        clearAtlas();
      },
      invalidateFontMetrics() {
        lastFontMetricsKey = '';
        clearAtlas();
      },
      syncFontMetricsIfNeeded() {
        if (syncFontMetrics()) {
          updateDimensions(false);
          return true;
        }
        return false;
      },
      getDpr() {
        return lastMeasuredDpr || resolveDpr();
      },
      needsCanvasSync() {
        return (
          lastFontMetricsKey === '' ||
          resolveDpr() !== lastMeasuredDpr ||
          atlasCanvas.width !== ATLAS_SIZE ||
          atlasCanvas.height !== ATLAS_SIZE ||
          canvas.width !== dimensions.device.canvas.width ||
          canvas.height !== dimensions.device.canvas.height
        );
      },
      releaseGpuMemory() {
        if (isDisposed) return;
        clearAtlas();
        if (canvas.width > 1 || canvas.height > 1) {
          canvas.width = 1;
          canvas.height = 1;
        }
        if (atlasCanvas.width > 1 || atlasCanvas.height > 1) {
          atlasCanvas.width = 1;
          atlasCanvas.height = 1;
        }
      },
      paintViewport() {
        if (isDisposed) return;
        ensureRenderServiceReady();
        if (this.needsCanvasSync()) {
          updateDimensions(false);
        }
        if (bufferService.rows > 0) {
          renderRows(0, bufferService.rows - 1);
        }
        try { core.viewport?._sync?.(); } catch {}
      },
      getAtlasGlyphCount() {
        return glyphMap.size;
      },
      forceRepaint() {
        if (isDisposed) return;
        ensureRenderServiceReady();
        updateDimensions(false);
        if (bufferService.rows > 0) {
          renderRows(0, bufferService.rows - 1);
        }
        try { core.viewport?._sync?.(); } catch {}
      },
      clear() {
        ctx.fillStyle = themeService.colors.background.css;
        ctx.fillRect(0, 0, canvas.width, canvas.height);
      },
      renderRows,
      dispose() {
        isDisposed = true;
        clearInterval(blinkTimer);
        redrawListeners.clear();
        canvas.removeEventListener('contextlost', onCanvasContextLost);
        canvas.removeEventListener('contextrestored', onCanvasContextRestored);
        atlasCanvas.removeEventListener('contextlost', onCanvasContextLost);
        atlasCanvas.removeEventListener('contextrestored', onCanvasContextRestored);
        for (const d of disposables) {
          try { d.dispose(); } catch {}
        }
        clearAtlas();
        canvas.remove();
      }
    };

    core._renderService.setRenderer(renderer);
    term._mdvFastRenderer = renderer;
    syncBlinkTimer();
    return renderer;
  }

  // =========================================================================
  // TERMINAL SEARCH (Ctrl+Shift+F): pure buffer search + per-pane floating bar
  // =========================================================================
  function searchTerminalBuffer(buf, query, { caseSensitive = false, regex = false, maxMatches = 5000 } = {}) {
    const matches = [];
    if (!query) return { matches };
    let re;
    try {
      const src = regex ? query : query.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      re = new RegExp(src, caseSensitive ? 'g' : 'gi');
    } catch {
      return { matches, error: 'Expresión regular inválida' };
    }
    const nullCell = typeof buf.getNullCell === 'function' ? buf.getNullCell() : null;
    let row = 0;
    while (row < buf.length && matches.length < maxMatches) {
      let text = '';
      const colMap = [];
      do {
        const line = buf.getLine(row);
        if (line) {
          if (nullCell && typeof line.getCell === 'function') {
            for (let c = 0; c < line.length; c++) {
              const cell = line.getCell(c, nullCell);
              if (!cell) break;
              const w = cell.getWidth();
              if (w === 0) continue;
              const ch = cell.getChars() || ' ';
              for (let u = 0; u < ch.length; u++) {
                colMap.push({ row, col: c, endCol: c + Math.max(1, w) - 1 });
              }
              text += ch;
            }
          } else {
            const s = line.translateToString(true);
            for (let c = 0; c < s.length; c++) colMap.push({ row, col: c, endCol: c });
            text += s;
          }
        }
        row++;
      } while (row < buf.length && buf.getLine(row)?.isWrapped);
      // trim trailing blanks of the logical line
      let end = text.length;
      while (end > 0 && text[end - 1] === ' ') end--;
      const logical = text.slice(0, end);
      re.lastIndex = 0;
      let m;
      while ((m = re.exec(logical)) && matches.length < maxMatches) {
        if (m[0].length === 0) {
          re.lastIndex++;
          continue;
        }
        const a = colMap[m.index];
        const b = colMap[m.index + m[0].length - 1];
        if (a && b) {
          matches.push({
            start: { row: a.row, col: a.col },
            end: { row: b.row, col: b.endCol }
          });
        }
      }
    }
    return { matches };
  }

  async function copyTextToClipboard(text) {
    if (!text) return false;
    if (navigator.clipboard?.writeText) {
      try {
        await navigator.clipboard.writeText(text);
        return true;
      } catch {}
    }
    try {
      const ta = document.createElement('textarea');
      ta.value = text;
      ta.setAttribute('readonly', '');
      ta.style.position = 'fixed';
      ta.style.opacity = '0';
      ta.style.pointerEvents = 'none';
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand('copy');
      ta.remove();
      if (ok) return true;
    } catch {}
    try {
      const res = await fetch('/api/clipboard', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ text })
      });
      if (res.ok) return true;
    } catch {}
    return false;
  }

  async function readTextFromClipboard() {
    // On macOS WKWebView, `navigator.clipboard.readText()` pops up Safari's floating "Paste" button.
    // Reading natively via `/api/clipboard` (`pbpaste`) pastes directly with zero confirmation popup!
    if (isMacPlatform || window.__MDV_NATIVE_MAC__) {
      try {
        const res = await fetch('/api/clipboard', { cache: 'no-store' });
        if (res.ok) {
          const data = await res.json();
          if (data?.ok && typeof data.text === 'string' && data.text.length > 0) {
            return data.text;
          }
        }
      } catch {}
    }
    if (window.__MDV_CLIPBOARD_READY__ && navigator.clipboard?.readText) {
      try {
        const txt = await navigator.clipboard.readText();
        if (typeof txt === 'string' && txt.length > 0) {
          return txt;
        }
      } catch {}
    }
    if (navigator.clipboard?.readText) {
      try {
        let shouldTryDirect = true;
        if (navigator.permissions?.query) {
          try {
            const perm = await navigator.permissions.query({ name: 'clipboard-read' });
            if (perm?.state === 'denied') shouldTryDirect = false;
          } catch {}
        }
        if (shouldTryDirect) {
          const direct = await Promise.race([
            navigator.clipboard.readText(),
            new Promise((_, reject) => setTimeout(() => reject(new Error('timeout')), 180))
          ]);
          if (typeof direct === 'string' && direct.length > 0) {
            return direct;
          }
        }
      } catch {}
    }
    try {
      const res = await fetch('/api/clipboard', { cache: 'no-store' });
      if (res.ok) {
        const data = await res.json();
        if (data?.ok && typeof data.text === 'string' && data.text.length > 0) {
          return data.text;
        }
      }
    } catch {}
    if (navigator.clipboard?.readText) {
      try {
        return await navigator.clipboard.readText();
      } catch {}
    }
    return '';
  }

  const prewarmClientDedupMap = new Map(); // key -> timestamp ms
  function requestPtyPrewarm({ cwd = '', wslDistro = '' } = {}) {
    const cleanCwd = String(cwd || '').trim();
    if (cleanCwd && parseInstaboxUri(cleanCwd)) return;
    const cleanWsl = String(wslDistro || '').trim();
    const effectiveCwd = cleanCwd || resolvePreferredCwd() || '';
    if (effectiveCwd && parseInstaboxUri(effectiveCwd)) return;
    const effectiveWsl = cleanWsl || resolveCurrentWslDistro() || '';
    const dedupKey = `${normalizeComparablePath(effectiveCwd)}||${effectiveWsl.toLowerCase()}`;
    const now = Date.now();
    const prevTs = prewarmClientDedupMap.get(dedupKey) || 0;
    if (now - prevTs < 6000) return;
    if (prewarmClientDedupMap.size > 64) {
      for (const [k, ts] of prewarmClientDedupMap.entries()) {
        if (now - ts > 15000) prewarmClientDedupMap.delete(k);
      }
    }
    prewarmClientDedupMap.set(dedupKey, now);
    const samplePane = activeTermPane();
    const cols = samplePane?.term?.cols || 90;
    const rows = samplePane?.term?.rows || 26;
    fetch('/api/pty/prewarm', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({
        cwd: effectiveCwd || undefined,
        wslDistro: effectiveWsl || undefined,
        cols,
        rows
      })
    }).catch(() => {});
  }

  function isSyntheticTerminalQueryReply(str) {
    if (!str || str.charCodeAt(0) !== 0x1b) return false;
    return /^\x1b(?:\[[?>=]?[\d;]*c|\[\??\d+;\d+R|\[0n|\[\??[\d;]+\$y|\[[468];\d+;\d+t|\[\?\d*u|\](?:4;\d+|5;\d+|1\d|52;[^;]*);[^\x07\x1b]*(?:\x07|\x1b\\)|P[01]\$r[\s\S]*?\x1b\\|P>\|[\s\S]*?\x1b\\|P![|][\s\S]*?\x1b\\)$/.test(
      str
    );
  }

  async function resolveClaudeSessionIdForPane(pane, opts = {}) {
    if (!pane || pane.dedicatedInstabox || (!pane.claudeActive && pane.claudeState === 'none')) {
      return '';
    }
    if (pane.resumedClaudeSessionId && !opts.force) return pane.resumedClaudeSessionId;
    if (pane._claudeSidResolveInFlight) {
      pane._claudeSidQueuedOpts = { ...(pane._claudeSidQueuedOpts || {}), ...opts };
      return '';
    }
    pane._claudeSidResolveInFlight = true;
    try {
      const paneCwd =
        (!pane.instabox && !parseInstaboxUri(pane.liveCwd) && pane.liveCwd) ||
        (!pane.instabox && pane.cwd) ||
        '';
      const paneWsl =
        (!pane.instabox && pane.wslDistro) || resolveCurrentWslDistro() || undefined;
      const knownTasks = buildKnownTasksForPaneClaudeLookup(pane);
      const excludeSessionIds = collectClaimedClaudeSessionIds({ excludePane: pane });
      const res = await fetch('/api/clickup/resolve-claude-session', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          sessionQuery: opts.sessionQuery || undefined,
          isContinue: Boolean(opts.isContinue),
          cwd: paneCwd || undefined,
          wslDistro: paneWsl,
          ptySessionId: pane.id,
          activeSinceMs: opts.activeSinceMs || pane.claudeWatchSince || undefined,
          oscTitle: pane.lastOscTitle || undefined,
          knownTasks,
          excludeSessionIds
        })
      });
      if (!res.ok) return '';
      const data = await res.json().catch(() => null);
      if (data?.ok && data.sessionTitle) {
        const cleanedTitle = cleanClaudeTabTitle(data.sessionTitle);
        if (cleanedTitle && pane.claudeSessionTitle !== cleanedTitle) {
          pane.claudeSessionTitle = cleanedTitle;
          renderWorkspaceTabBar();
        }
      }
      const candSid = String(data?.sessionId || '').trim();
      if (
        data?.ok &&
        candSid &&
        (pane.claudeActive || pane.claudeState !== 'none') &&
        (opts.sessionQuery || !isClaudeSessionIdClaimedByOtherPane(pane, candSid))
      ) {
        pane.resumedClaudeSessionId = candSid;
        scheduleSaveWorkspaceState();
        return pane.resumedClaudeSessionId;
      }
      return '';
    } catch {
      return '';
    } finally {
      pane._claudeSidResolveInFlight = false;
      const queued = pane._claudeSidQueuedOpts;
      pane._claudeSidQueuedOpts = null;
      if (queued && !pane.resumedClaudeSessionId && (pane.claudeActive || pane.claudeState !== 'none')) {
        resolveClaudeSessionIdForPane(pane, queued);
      }
    }
  }

  const claimedAutoResumeSessionIds = new Set();
  const claimedAutoResumeCwds = new Set();
  let autoResumeResolveChain = Promise.resolve();

  function runAutoResumeCommandOnPane(pane, cmdLine) {
    pane._runningAutoResumeCmd = true;
    try {
      pane.runShellCommand(cmdLine);
    } finally {
      pane._runningAutoResumeCmd = false;
    }
  }

  async function triggerAutoResumeClaudeForPane(pane, autoRes) {
    if (!pane || pane.dedicatedInstabox || !autoRes) return;
    pane.claudeActive = true;
    pane._backendConfirmedClaudeActive = false;
    pane.claudeAutoResumeGraceUntil = Date.now() + 20000;
    const paneCwd =
      (!pane.instabox && !parseInstaboxUri(pane.liveCwd) && pane.liveCwd) ||
      (!pane.instabox && pane.cwd) ||
      '';
    const normCwd = normalizeComparablePath(paneCwd);
    let rawSid = String(autoRes.sessionId || '').trim();
    if (rawSid && /^[A-Za-z0-9._-]+$/.test(rawSid)) {
      claimedAutoResumeSessionIds.add(rawSid);
      if (normCwd) claimedAutoResumeCwds.add(normCwd);
      pane.resumedClaudeSessionId = rawSid;
      runAutoResumeCommandOnPane(pane, `claude --resume "${rawSid}"`);
    } else {
      const resolveStep = autoResumeResolveChain.then(async () => {
        let resolvedSid = '';
        let cwdAlreadyClaimedBeforeUs = Boolean(normCwd && claimedAutoResumeCwds.has(normCwd));
        try {
          const paneWsl =
            (!pane.instabox && pane.wslDistro) || resolveCurrentWslDistro() || undefined;
          const knownTasks = buildKnownTasksForPaneClaudeLookup(pane);
          const excludeSessionIds = collectClaimedClaudeSessionIds({ excludePane: pane });
          const res = await fetch('/api/clickup/resolve-claude-session', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({
              isContinue: true,
              cwd: paneCwd || undefined,
              wslDistro: paneWsl,
              ptySessionId: pane.id,
              knownTasks,
              excludeSessionIds
            })
          });
          if (res.ok) {
            const data = await res.json().catch(() => null);
            const cand = String(data?.sessionId || '').trim();
            if (
              data?.ok &&
              cand &&
              /^[A-Za-z0-9._-]+$/.test(cand) &&
              !isClaudeSessionIdClaimedByOtherPane(pane, cand) &&
              !Array.from(claimedAutoResumeSessionIds).some(
                (s) => s.toLowerCase() === cand.toLowerCase()
              )
            ) {
              resolvedSid = cand;
            }
          }
        } catch {}
        if (resolvedSid) {
          claimedAutoResumeSessionIds.add(resolvedSid);
          if (normCwd) claimedAutoResumeCwds.add(normCwd);
          pane.resumedClaudeSessionId = resolvedSid;
          scheduleSaveWorkspaceState();
          runAutoResumeCommandOnPane(pane, `claude --resume "${resolvedSid}"`);
        } else if (cwdAlreadyClaimedBeforeUs) {
          // Another restored pane in this exact directory already claimed the existing session(s) on disk
          // (e.g. this 2nd pane had an empty 0-message `claude` welcome screen before restart):
          // start a fresh `claude` session rather than opening a duplicate of the sibling pane's chat!
          runAutoResumeCommandOnPane(pane, 'claude');
        } else {
          if (normCwd) claimedAutoResumeCwds.add(normCwd);
          runAutoResumeCommandOnPane(pane, 'claude --continue');
        }
      });
      autoResumeResolveChain = resolveStep.catch(() => {});
      await resolveStep;
    }
    if (!window.__mdvAutoResumeToasted) {
      window.__mdvAutoResumeToasted = true;
      showToast('Retomando chats de Claude…');
    }
  }

  function schedulePaneClaudeSessionIdTrack(pane, delaysMs = [700, 2000, 4800], opts = {}) {
    if (!pane || pane.dedicatedInstabox) return;
    if (!pane.claudeWatchTimers) pane.claudeWatchTimers = new Set();
    for (const ms of delaysMs) {
      const t = setTimeout(() => {
        pane.claudeWatchTimers?.delete(t);
        if ((!pane.claudeActive && pane.claudeState === 'none') || pane.resumedClaudeSessionId) {
          return;
        }
        resolveClaudeSessionIdForPane(pane, opts);
      }, ms);
      pane.claudeWatchTimers.add(t);
    }
  }

  function createTerminalPane({
    id: requestedId = '',
    tabId = '',
    cwd = '',
    explicitCwd = false,
    wslDistro = '',
    dedicatedInstabox = undefined,
    instabox = null,
    remoteCwd = '',
    taskMeta = null,
    worktreeMeta = null,
    pendingAutoResumeClaude = null
  } = {}) {
    ensureDefaultWorkspaceTab();
    const assignedTabId = String(tabId || activeWorkspaceTabId || '').trim();
    let id = requestedId ? String(requestedId).trim() : '';
    if (id) {
      const m = /^term-(\d+)$/.exec(id);
      if (m) {
        const num = Number(m[1]);
        if (Number.isFinite(num) && num >= nextNodeSeq) {
          nextNodeSeq = num + 1;
        }
      }
    } else {
      id = `term-${nextNodeSeq++}`;
    }
    const parsedFromCwd = parseInstaboxUri(cwd);
    const effectiveIbx = instabox || parsedFromCwd?.boxName || null;
    const isDedicatedIbx =
      dedicatedInstabox !== undefined ? Boolean(dedicatedInstabox && effectiveIbx) : Boolean(effectiveIbx);
    const effectiveRemoteCwd = remoteCwd || parsedFromCwd?.remotePath || (effectiveIbx ? '~' : '');
    const effectiveWslDistro = isDedicatedIbx
      ? ''
      : (findInstalledWslDistro(wslDistro)?.name || String(wslDistro || '').trim() || resolveCurrentWslDistro());
    const cleanInputCwd = parsedFromCwd ? '' : String(cwd || '').trim();
    let targetCwd = isDedicatedIbx
      ? resolvePreferredCwd()
      : cleanInputCwd
        ? cleanInputCwd
        : resolvePreferredCwd() || '';
    const fallbackLeaf = wslState.available || initCfg.platform === 'windows' ? 'wsl' : '~';
    const shortDir = effectiveIbx
      ? effectiveRemoteCwd === '~' || effectiveRemoteCwd === '/'
        ? effectiveRemoteCwd
        : effectiveRemoteCwd.split('/').filter(Boolean).pop() || '~'
      : targetCwd.split(/[/\\]/).filter(Boolean).pop() || fallbackLeaf;
    const headerTitle = worktreeMeta
      ? `worktree (${worktreeMeta.repo || shortDir})`
      : taskMeta
        ? taskMeta.name
        : effectiveIbx
          ? `${effectiveIbx} (${shortDir})`
          : `${defaultLocalTermPrefix()} (${shortDir})`;
    const section = document.createElement('section');
    section.className = 'mdv-pane';
    section.setAttribute('data-pane-id', id);
    section.setAttribute('data-pane-kind', 'terminal');
    if (taskMeta?.id || worktreeMeta?.taskId) {
      section.setAttribute('data-task-id', taskMeta?.id || worktreeMeta?.taskId);
    }
    section.innerHTML = `
      ${buildPaneHeaderHtml(
        id,
        'terminal',
        headerTitle,
        taskMeta,
        worktreeMeta,
        effectiveIbx,
        wslState.available ? effectiveWslDistro : null
      )}
      <div class="mdv-terminal-wrap">
        <div class="mdv-terminal-mount"></div>
        <div class="mdv-term-task-prompt" data-pane-task-prompt hidden></div>
      </div>`;

    const wrapEl = section.querySelector('.mdv-terminal-wrap');
    const mountEl = section.querySelector('.mdv-terminal-mount');
    const taskPromptEl = section.querySelector('[data-pane-task-prompt]');
    const titleEl = section.querySelector('[data-pane-title]');
    const activityPillEl = section.querySelector('[data-pane-activity]');
    const mdChipEl = section.querySelector('[data-pane-md-chip]');
    const wslBadgeEl = section.querySelector('[data-pane-wsl-badge]');
    const ibxBadgeEl = section.querySelector('[data-pane-ibx-badge]');
    let wtSlotEl = section.querySelector('[data-pane-wt-slot]');
    const setHomeBtnEl = section.querySelector('[data-pane-set-home]');
    const zoomBtnEl = section.querySelector('[data-pane-zoom]');

    const termPx = computeTermFontSize(zoomPercent);
    const term = window.Terminal
      ? new window.Terminal({
          cursorBlink: false,
          fastScrollModifier: 'shift',
          fastScrollSensitivity: 5,
          fontSize: termPx,
          fontFamily: resolveTermFontStack(),
          lineHeight: 1.16,
          scrollback: 3000,
          overviewRulerWidth: 0,
          allowProposedApi: true,
          linkHandler: {
            activate(ev, text) {
              const normalized = normalizeTerminalUrl(text);
              if (!normalized) return;
              const run = () => openBrowserPicker(normalized);
              if (pane?.handleTerminalLinkActivate) {
                pane.handleTerminalLinkActivate(ev, run);
                return;
              }
              if (term?.hasSelection?.()) return;
              if (ev && typeof ev.button === 'number' && ev.button !== 0) return;
              run();
            }
          },
          theme: XTERM_THEMES[currentThemeName()] || XTERM_THEMES.tokyo
        })
      : null;

    const fitAddon = term && window.FitAddon ? new window.FitAddon.FitAddon() : null;
    if (term && fitAddon) {
      term.loadAddon(fitAddon);
    }

    let ws = null;
    let fastRenderer = null;
    let connectShellFn = null;
    let resizeObserver = null;
    let resizeRaf = 0;
    let nativeCtrlVPasteFallbackTimer = 0;
    let awaitingNativeCtrlVPaste = false;
    let awaitingFromFlyout = false;
    let suppressCtrlCUntilKeyUp = false;
    const paneLinkGuard = {
      hadSelectionOnDown: false,
      wasFocusedOnDown: false,
      pointerDownRecordedAt: 0,
      downX: 0,
      downY: 0,
      moved: false,
      openTimer: 0
    };
    let lastSentCols = 0;
    let lastSentRows = 0;
    let lastFitMountW = 0;
    let lastFitMountH = 0;
    let desiredOutputPaused = null;
    let serverOutputPaused = false;
    let disposed = false;
    let shellReady = false;
    let backendShellReady = false;
    let readyTimer = null;
    let promoteReadyTimer = 0;
    let connectSeq = 0;
    let reconnectTimer = 0;
    let reconnectAttempts = 0;
    let intentionalExit = false;
    let pongDeadlineTimer = 0;
    let connectedAt = 0;
    let hadUserInputOnConn = false;
    let retriedFallbackCwd = false;
    let flushingPendingInput = false;
    const pendingInputQueue = [];
    const startupAutoCommands = [];

    // Per-pane single-VSync output path + burst coalescer:
    // Interactive frames (up to 64 KiB/frame — covers full TrueColor Vim/Neovim `j`/`k` redraws!) feed xterm.js
    // synchronously with 0 extra RAF delay so they render on the very next display VSync (120Hz/144Hz ready),
    // while massive `cat` dumps (>64 KiB/frame) coalesce safely in writeQueue without blocking input!
    const MAX_QUEUED_WRITE_BYTES = 4 * 1024 * 1024;
    const MAX_SYNC_FRAME_BYTES = 65536;
    let writeQueue = [];
    let writeQueueBytes = 0;
    let writeRaf = 0;
    let writeFallbackTimer = 0;
    let syncFrameBytes = 0;
    let syncFrameResetRaf = 0;
    let expectingReplayBinary = false;
    let activeReplayWrites = 0;

    const cancelScheduledWriteFlush = () => {
      if (writeRaf) {
        cancelAnimationFrame(writeRaf);
        writeRaf = 0;
      }
      if (writeFallbackTimer) {
        clearTimeout(writeFallbackTimer);
        writeFallbackTimer = 0;
      }
    };

    const clearPendingWriteQueue = () => {
      writeQueue = [];
      writeQueueBytes = 0;
      syncFrameBytes = 0;
      if (syncFrameResetRaf) {
        cancelAnimationFrame(syncFrameResetRaf);
        syncFrameResetRaf = 0;
      }
      activeReplayWrites = 0;
      cancelScheduledWriteFlush();
    };

    const scheduleWriteFlush = () => {
      if (!writeRaf) {
        writeRaf = requestAnimationFrame(flushWriteQueue);
      }
      if (!writeFallbackTimer) {
        writeFallbackTimer = setTimeout(flushWriteQueue, 32);
      }
    };

    const ensureTermRenderAwake = (repaintIfStale = true) => {
      const rs = term?._core?._renderService;
      if (!rs) return false;
      rs._registerIntersectionObserver = () => {};
      rs._handleIntersectionChange = () => {};
      try { rs._observerDisposable?.clear?.(); } catch {}
      if (rs._isPaused || rs._needsFullRefresh) {
        rs._isPaused = false;
        try { rs._pausedResizeTask?.flush?.(); } catch {}
        rs._needsFullRefresh = false;
        if (repaintIfStale && !isPaneEffectivelyHidden(pane)) {
          fastRenderer?.paintViewport?.();
        }
        return true;
      }
      return false;
    };

    const flushWriteQueue = () => {
      cancelScheduledWriteFlush();
      if (disposed || !term || writeQueue.length === 0) {
        writeQueue = [];
        writeQueueBytes = 0;
        return;
      }
      if (!isPaneEffectivelyHidden(pane)) {
        ensureTermRenderAwake();
      }
      // Cap per-frame write at 131 KiB so a massive `cat` dump never blocks keystrokes
      const MAX_FRAME_BYTES = 131072;
      if (writeQueue.length === 1 && writeQueue[0].byteLength <= MAX_FRAME_BYTES) {
        const single = writeQueue[0];
        writeQueue = [];
        writeQueueBytes = 0;
        term.write(single);
        return;
      }
      let takeCount = 0;
      let takeBytes = 0;
      while (takeCount < writeQueue.length && (takeBytes + writeQueue[takeCount].byteLength <= MAX_FRAME_BYTES || takeCount === 0)) {
        takeBytes += writeQueue[takeCount].byteLength;
        takeCount++;
      }
      const chunks = writeQueue.splice(0, takeCount);
      writeQueueBytes = Math.max(0, writeQueueBytes - takeBytes);
      if (chunks.length === 1) {
        term.write(chunks[0]);
      } else {
        const merged = new Uint8Array(takeBytes);
        let offset = 0;
        for (const c of chunks) {
          merged.set(c, offset);
          offset += c.byteLength;
        }
        term.write(merged);
      }
      if (writeQueue.length > 0) {
        scheduleWriteFlush();
      }
    };

    const enqueuePtyOutput = (arrayBuf, isReplayChunk = false) => {
      if (disposed || isPaneEffectivelyHidden(pane) || !term) return;
      const u8 = new Uint8Array(arrayBuf);
      if (u8.byteLength === 0) return;
      ensureTermRenderAwake();
      if (isReplayChunk) {
        if (writeQueue.length > 0) {
          flushWriteQueue();
        }
        activeReplayWrites++;
        let replayHoldReleased = false;
        const releaseReplayHold = () => {
          if (replayHoldReleased) return;
          replayHoldReleased = true;
          clearTimeout(replayGuard);
          activeReplayWrites = Math.max(0, activeReplayWrites - 1);
          if (activeReplayWrites === 0 && backendShellReady && !shellReady) {
            schedulePromoteShellReady(0);
          }
        };
        const finalizeReplayRender = () => {
          releaseReplayHold();
          if (!disposed && !isPaneEffectivelyHidden(pane) && term) {
            try {
              const coreSvc = term._core?.coreService || term._core?._coreService;
              if (coreSvc?.decPrivateModes?.synchronizedOutput) {
                coreSvc.decPrivateModes.synchronizedOutput = false;
              }
              term._core?._renderService?._syncOutputHandler?.flush?.();
            } catch {}
            pane.fitTerminal(false, { repaint: true });
          }
        };
        const replayGuard = setTimeout(() => {
          releaseReplayHold();
          if (!disposed && !isPaneEffectivelyHidden(pane)) {
            fastRenderer?.paintViewport?.();
          }
        }, 900);
        term.write(u8, finalizeReplayRender);
        return;
      }
      // Zero-delay synchronous path for interactive echoes & full Vim/Neovim redraws (<= 64 KiB per frame)
      if (
        !writeRaf &&
        !writeFallbackTimer &&
        writeQueue.length === 0 &&
        syncFrameBytes + u8.byteLength <= MAX_SYNC_FRAME_BYTES
      ) {
        syncFrameBytes += u8.byteLength;
        if (!syncFrameResetRaf) {
          syncFrameResetRaf = requestAnimationFrame(() => {
            syncFrameResetRaf = 0;
            syncFrameBytes = 0;
          });
        }
        term.write(u8);
        return;
      }
      if (writeQueueBytes + u8.byteLength > MAX_QUEUED_WRITE_BYTES) {
        while (writeQueue.length > 0 && writeQueueBytes + u8.byteLength > MAX_QUEUED_WRITE_BYTES) {
          const dropped = writeQueue.shift();
          writeQueueBytes = Math.max(0, writeQueueBytes - (dropped?.byteLength || 0));
        }
      }
      writeQueue.push(u8);
      writeQueueBytes += u8.byteLength;
      scheduleWriteFlush();
    };

    const closeCurrentSocket = () => {
      if (pongDeadlineTimer) {
        clearTimeout(pongDeadlineTimer);
        pongDeadlineTimer = 0;
      }
      if (ws) {
        const prev = ws;
        ws = null;
        try {
          prev.onopen = null;
          prev.onmessage = null;
          prev.onerror = null;
          prev.onclose = null;
          prev.close();
        } catch {}
      }
    };

    const sendRawInput = (str) => {
      if (ws && ws.readyState === WebSocket.OPEN && str) {
        ws.send(encodePtyInputFast(str));
      }
    };

    const enqueuePendingInput = (entry) => {
      if (!entry) return;
      if (entry.kind === 'raw') {
        if (!entry.data) return;
        const last = pendingInputQueue[pendingInputQueue.length - 1];
        if (last && last.kind === 'raw' && last.data.length + entry.data.length <= 16384) {
          last.data += entry.data;
          return;
        }
      }
      if (pendingInputQueue.length >= 256) {
        const dropIdx = pendingInputQueue.findIndex((it) => it.kind !== 'cmd');
        if (dropIdx >= 0) pendingInputQueue.splice(dropIdx, 1);
        else pendingInputQueue.shift();
      }
      pendingInputQueue.push(entry);
    };

    const isBufferAwaitingInteractiveStartup = () => {
      try {
        const buf = term?.buffer?.active;
        if (!buf || typeof buf.getLine !== 'function') return false;
        const maxRow = Math.min(
          (buf.baseY || 0) + (buf.cursorY || 0) + 2,
          Math.max(0, (buf.length || 1) - 1)
        );
        let checked = 0;
        for (let r = maxRow; r >= 0 && checked < 5; r--) {
          const lineObj = buf.getLine(r);
          if (!lineObj) continue;
          const txt = String(lineObj.translateToString(true) || '').trim();
          if (!txt) continue;
          checked++;
          const low = txt.toLowerCase();
          if (
            low.includes('passphrase') ||
            low.endsWith('password:') ||
            low.endsWith('[y/n]') ||
            low.endsWith('[y/n]:') ||
            low.endsWith('(y/n)') ||
            low.endsWith('(y/n)?') ||
            low.endsWith('(yes/no)?') ||
            low.endsWith('continue?') ||
            (low.includes('waiting') && low.includes('for lock'))
          ) {
            return true;
          }
          // Only inspect the latest non-empty prompt line so older scrollback doesn't false-trigger
          break;
        }
      } catch {}
      return false;
    };

    const hasQueuedStartupCmdOrPaste = () =>
      pendingInputQueue.some((it) => it.kind === 'cmd' || it.kind === 'paste');

    const flushRawPendingInputOnly = () => {
      if (disposed || !ws || ws.readyState !== WebSocket.OPEN || pendingInputQueue.length === 0) {
        return;
      }
      for (let i = 0; i < pendingInputQueue.length; ) {
        if (pendingInputQueue[i]?.kind === 'raw') {
          const [item] = pendingInputQueue.splice(i, 1);
          if (item?.data) sendRawInput(item.data);
        } else {
          i++;
        }
      }
    };

    const flushPendingInputQueue = () => {
      if (
        flushingPendingInput ||
        disposed ||
        !shellReady ||
        !ws ||
        ws.readyState !== WebSocket.OPEN ||
        pendingInputQueue.length === 0
      ) {
        return;
      }
      flushingPendingInput = true;
      try {
        if (!isPaneEffectivelyHidden(pane)) {
          pane.fitTerminal();
        }
        while (
          pendingInputQueue.length > 0 &&
          !disposed &&
          shellReady &&
          ws &&
          ws.readyState === WebSocket.OPEN
        ) {
          const item = pendingInputQueue.shift();
          if (!item) continue;
          if (item.kind === 'cmd') {
            sendRawInput(`${item.cmdLine}\r`);
          } else if (item.kind === 'paste') {
            if (term) {
              term.paste(item.text);
            } else {
              sendRawInput(item.text);
            }
          } else if (item.kind === 'raw') {
            sendRawInput(item.data);
          }
        }
      } finally {
        flushingPendingInput = false;
      }
    };

    let promoteWaitStartedAt = 0;
    let resizeSettledForConn = false;
    let lastNonReplayOutputAt = 0;
    const schedulePromoteShellReady = (delayMs = 0) => {
      if (disposed || shellReady || !backendShellReady) return;
      clearTimeout(promoteReadyTimer);
      promoteReadyTimer = 0;
      if (!promoteWaitStartedAt) {
        promoteWaitStartedAt = Date.now();
      }
      const runCheck = () => {
        promoteReadyTimer = 0;
        if (disposed || shellReady || !backendShellReady) return;
        if (!ws || ws.readyState !== WebSocket.OPEN) return;

        // Wait briefly for initial replay buffer write so xterm processes `?2004h` (bracketed paste)
        // and prompt escape codes before flushing queued pastes or commands!
        const nowTs = Date.now();
        const elapsedPromote = nowTs - promoteWaitStartedAt;
        const waitingReplay =
          (expectingReplayBinary || activeReplayWrites > 0 || writeQueue.length > 0) &&
          elapsedPromote < 380;
        if (waitingReplay) {
          promoteReadyTimer = setTimeout(runCheck, 14);
          return;
        }

        // Wait for any active shell startup / SIGWINCH prompt redraw burst to settle (< 45ms quiet)
        if (
          pendingInputQueue.length > 0 &&
          lastNonReplayOutputAt > 0 &&
          nowTs - lastNonReplayOutputAt < 45 &&
          elapsedPromote < 520
        ) {
          promoteReadyTimer = setTimeout(runCheck, 35);
          return;
        }

        let dimsJustChanged = false;
        if (!isPaneEffectivelyHidden(pane)) {
          const prevCols = lastSentCols;
          const prevRows = lastSentRows;
          pane.fitTerminal();
          dimsJustChanged =
            prevCols > 0 &&
            prevRows > 0 &&
            (lastSentCols !== prevCols || lastSentRows !== prevRows);
        }

        if (dimsJustChanged && pendingInputQueue.length > 0 && !resizeSettledForConn) {
          resizeSettledForConn = true;
          promoteReadyTimer = setTimeout(runCheck, 45);
          return;
        }

        clearTimeout(readyTimer);
        readyTimer = null;
        shellReady = true;
        flushPendingInputQueue();
      };

      if (delayMs > 0) {
        promoteReadyTimer = setTimeout(runCheck, delayMs);
      } else if (!isPaneEffectivelyHidden(pane) && document.visibilityState !== 'hidden') {
        requestAnimationFrame(() => {
          if (!disposed && !shellReady && backendShellReady) {
            runCheck();
          }
        });
      } else {
        promoteReadyTimer = setTimeout(runCheck, 12);
      }
    };

    let lastProgrammaticPasteAt = 0;
    const deliverPasteText = (text) => {
      if (!text || disposed) return;
      lastProgrammaticPasteAt = Date.now();
      hadUserInputOnConn = true;
      pane.hadUserInput = true;
      if (!ws || (ws.readyState !== WebSocket.OPEN && ws.readyState !== WebSocket.CONNECTING)) {
        pane.ensureHealthyConnection({ afterWake: false });
      }
      if (
        !shellReady &&
        ws &&
        ws.readyState === WebSocket.OPEN &&
        isBufferAwaitingInteractiveStartup()
      ) {
        // Direct raw write (no bracketed-paste ESC codes) when typing/pasting an SSH passphrase during `.bashrc`!
        sendRawInput(text);
        return;
      }
      if (
        shellReady &&
        ws &&
        ws.readyState === WebSocket.OPEN &&
        pendingInputQueue.length === 0
      ) {
        if (term) {
          term.paste(text);
        } else {
          sendRawInput(text);
        }
      } else {
        enqueuePendingInput({ kind: 'paste', text });
      }
    };

    const deliverUserKeystroke = (seq) => {
      if (!seq || disposed) return;
      hadUserInputOnConn = true;
      if (!ws || (ws.readyState !== WebSocket.OPEN && ws.readyState !== WebSocket.CONNECTING)) {
        pane.ensureHealthyConnection({ afterWake: false });
      }
      if (
        ws &&
        ws.readyState === WebSocket.OPEN &&
        ((shellReady && pendingInputQueue.length === 0) ||
          !hasQueuedStartupCmdOrPaste() ||
          isBufferAwaitingInteractiveStartup())
      ) {
        sendRawInput(seq);
      } else {
        enqueuePendingInput({ kind: 'raw', data: seq });
      }
    };

    const termSearch = (() => {
      const st = {
        query: '',
        caseSensitive: false,
        regex: false,
        matches: [],
        active: -1,
        error: '',
        timer: 0,
        writeTimer: 0,
        bar: null,
        input: null,
        counter: null,
        unsub: null
      };

      const centerOn = (m) => {
        if (!term || !m) return;
        try {
          const top = term.buffer.active.viewportY;
          if (m.start.row < top || m.start.row >= top + term.rows) {
            term.scrollToLine(Math.max(0, m.start.row - Math.floor(term.rows / 2)));
          }
        } catch {}
      };

      const paint = () => {
        fastRenderer?.setSearchHighlights?.(st.matches, st.active);
        if (!st.counter) return;
        st.bar?.classList.toggle('is-error', Boolean(st.error));
        st.bar?.classList.toggle('is-nomatch', Boolean(st.query) && !st.error && st.matches.length === 0);
        if (st.error) {
          st.counter.textContent = st.error;
        } else if (!st.query) {
          st.counter.textContent = '';
        } else if (st.matches.length === 0) {
          st.counter.textContent = '0/0';
        } else {
          st.counter.textContent = `${st.active + 1}/${st.matches.length}${st.matches.length >= 5000 ? '+' : ''}`;
        }
      };

      const run = ({ keepActive = false } = {}) => {
        if (!term) return;
        const prev = keepActive && st.active >= 0 ? st.matches[st.active] : null;
        const res = searchTerminalBuffer(term.buffer.active, st.query, {
          caseSensitive: st.caseSensitive,
          regex: st.regex
        });
        st.error = res.error || '';
        if (st.error) {
          paint();
          return;
        }
        st.matches = res.matches;
        if (!st.matches.length) {
          st.active = -1;
        } else if (prev) {
          const same = st.matches.findIndex(
            (m) => m.start.row === prev.start.row && m.start.col === prev.start.col
          );
          st.active = same >= 0 ? same : Math.min(st.active, st.matches.length - 1);
        } else {
          const top = term.buffer.active.viewportY;
          const first = st.matches.findIndex((m) => m.start.row >= top);
          st.active = first >= 0 ? first : 0;
          centerOn(st.matches[st.active]);
        }
        paint();
      };

      const step = (dir) => {
        if (!st.matches.length) return;
        st.active = (st.active + dir + st.matches.length) % st.matches.length;
        centerOn(st.matches[st.active]);
        paint();
      };

      const schedule = (opts) => {
        clearTimeout(st.timer);
        st.timer = setTimeout(() => run(opts), 120);
      };

      const ensureBar = () => {
        if (st.bar) return;
        const bar = document.createElement('div');
        bar.className = 'mdv-term-search';
        bar.hidden = true;
        bar.innerHTML = `
          <input type="text" class="mdv-term-search-input" placeholder="Buscar en terminal..." spellcheck="false" autocomplete="off" />
          <span class="mdv-term-search-count"></span>
          <button type="button" class="mdv-term-search-btn" data-ts="prev" title="Anterior (Shift+Enter)">\u2191</button>
          <button type="button" class="mdv-term-search-btn" data-ts="next" title="Siguiente (Enter)">\u2193</button>
          <button type="button" class="mdv-term-search-btn" data-ts="case" title="Distinguir may\u00fasculas (Alt+C)">aA</button>
          <button type="button" class="mdv-term-search-btn" data-ts="regex" title="Expresi\u00f3n regular (Alt+R)">.*</button>
          <button type="button" class="mdv-term-search-btn" data-ts="close" title="Cerrar (Esc)">\u2715</button>`;
        st.bar = bar;
        st.input = bar.querySelector('input');
        st.counter = bar.querySelector('.mdv-term-search-count');
        wrapEl.appendChild(bar);

        const toggleOpt = (key, btnKey) => {
          st[key] = !st[key];
          bar.querySelector(`[data-ts="${btnKey}"]`)?.classList.toggle('is-active', st[key]);
          run();
        };
        st.input.addEventListener('input', () => {
          st.query = st.input.value;
          schedule();
        });
        st.input.addEventListener('keydown', (e) => {
          e.stopPropagation();
          if (e.key === 'Enter') {
            e.preventDefault();
            if (st.timer) {
              clearTimeout(st.timer);
              st.timer = 0;
              run();
            } else {
              step(e.shiftKey ? -1 : 1);
            }
          } else if (e.key === 'Escape') {
            e.preventDefault();
            api.close();
          } else if (e.altKey && (e.code === 'KeyC' || e.key.toLowerCase() === 'c')) {
            e.preventDefault();
            toggleOpt('caseSensitive', 'case');
          } else if (e.altKey && (e.code === 'KeyR' || e.key.toLowerCase() === 'r')) {
            e.preventDefault();
            toggleOpt('regex', 'regex');
          } else if (
            e.shiftKey &&
            (e.code === 'KeyF' || e.key.toLowerCase() === 'f') &&
            (isMacPlatform ? e.metaKey : e.ctrlKey)
          ) {
            e.preventDefault();
            st.input.select();
          }
        });
        bar.addEventListener('mousedown', (e) => {
          if (!e.target.closest('input')) e.preventDefault();
        });
        bar.addEventListener('click', (e) => {
          const b = e.target.closest('[data-ts]');
          if (!b) return;
          const k = b.getAttribute('data-ts');
          if (k === 'next') step(1);
          else if (k === 'prev') step(-1);
          else if (k === 'case') toggleOpt('caseSensitive', 'case');
          else if (k === 'regex') toggleOpt('regex', 'regex');
          else if (k === 'close') api.close();
        });
      };

      const api = {
        open() {
          if (disposed || !term || pane.isHidden) return;
          ensureBar();
          const sel = term.hasSelection?.() ? term.getSelection() : '';
          if (sel && !sel.includes('\n') && sel.length <= 200) {
            st.query = sel;
            st.input.value = sel;
          }
          st.bar.hidden = false;
          if (!st.unsub && term.onWriteParsed) {
            st.unsub = term.onWriteParsed(() => {
              if (st.bar?.hidden || !st.query) return;
              clearTimeout(st.writeTimer);
              st.writeTimer = setTimeout(() => run({ keepActive: true }), 300);
            });
          }
          st.input.focus();
          st.input.select();
          if (st.query) run();
        },
        close() {
          clearTimeout(st.timer);
          clearTimeout(st.writeTimer);
          st.timer = 0;
          if (st.bar) st.bar.hidden = true;
          st.matches = [];
          st.active = -1;
          fastRenderer?.setSearchHighlights?.([], -1);
          try {
            st.unsub?.dispose?.();
          } catch {}
          st.unsub = null;
          if (!pane.isHidden) term?.focus?.();
        },
        isOpen: () => Boolean(st.bar && !st.bar.hidden)
      };
      return api;
    })();

    const initialLiveCwd = effectiveIbx
      ? `instabox://${effectiveIbx}${effectiveRemoteCwd === '~' ? '/~' : effectiveRemoteCwd.startsWith('~/') ? `/${effectiveRemoteCwd}` : effectiveRemoteCwd}`
      : targetCwd;

    const pane = {
      type: 'pane',
      id,
      kind: 'terminal',
      tabId: assignedTabId,
      cwd: targetCwd,
      localCwd: targetCwd,
      liveCwd: initialLiveCwd,
      wslDistro: effectiveWslDistro,
      dedicatedInstabox: isDedicatedIbx,
      instabox: effectiveIbx,
      remoteCwd: effectiveRemoteCwd,
      hasCustomOscTitle: false,
      lastOscTitle: '',
      claudeSessionTitle: '',
      explicitCwd: Boolean(explicitCwd || cleanInputCwd),
      taskMeta: taskMeta || null,
      worktreeMeta: worktreeMeta || null,
      worktrees: [],
      hadUserInput: false,
      claudeActive: Boolean(!isDedicatedIbx && pendingAutoResumeClaude),
      _backendConfirmedClaudeActive: false,
      claudeAutoResumeGraceUntil:
        !isDedicatedIbx && pendingAutoResumeClaude ? Date.now() + 20000 : 0,
      resumedClaudeSessionId:
        !isDedicatedIbx && pendingAutoResumeClaude?.sessionId
          ? String(pendingAutoResumeClaude.sessionId).trim()
          : '',
      pendingAutoResumeClaude: pendingAutoResumeClaude || null,
      claudeWatchSince: 0,
      claudeLaunchMode: '',
      claudeResolveInFlight: false,
      claudeResolveQueuedOpts: null,
      _claudeSidQueuedOpts: null,
      claudeWatchTimers: new Set(),
      taskPromptEl,
      dismissedTaskKeys: new Set(),
      pendingTaskOffer: null,
      activityPillEl,
      mdChipEl,
      mdAct: null,
      wslBadgeEl,
      ibxBadgeEl,
      wtSlotEl,
      setHomeBtnEl,
      zoomBtnEl,
      claudeState: 'none',
      workingSince: 0,
      bgDone: false,
      isHidden: false,
      el: section,
      section,
      mountEl,
      titleEl,
      term,
      fitAddon,
      syncTaskMeta(nextMeta) {
        taskMeta = nextMeta || null;
        pane.taskMeta = taskMeta;
        if (ws && ws.readyState === WebSocket.OPEN) {
          try {
            ws.send(JSON.stringify({ type: 'set_task_meta', taskMeta }));
          } catch {}
        }
      },
      async switchWslDistro(nextDistro) {
        const cleanedDistro = String(nextDistro || '').trim();
        if (disposed || !cleanedDistro) return;
        pane.dedicatedInstabox = false;
        pane.instabox = null;
        pane.remoteCwd = '';
        pane.wslDistro = cleanedDistro;
        pane.hasCustomOscTitle = false;
        if (pane.ibxBadgeEl) pane.ibxBadgeEl.hidden = true;
        if (pane.wslBadgeEl) {
          pane.wslBadgeEl.textContent = cleanedDistro;
          pane.wslBadgeEl.title = `Instancia WSL: ${cleanedDistro} (clic para cambiar)`;
        }
        syncWslTopbarLabel();
        const uncMatch = String(targetCwd || '')
          .replace(/\//g, '\\')
          .match(/^\\\\wsl(?:\.localhost|\$)\\([^\\]+)(?:\\|$)/i);
        if (uncMatch && uncMatch[1].toLowerCase() !== cleanedDistro.toLowerCase()) {
          targetCwd = initCfg.localLaunchDir || '';
          pane.cwd = targetCwd;
          pane.liveCwd = targetCwd;
        }
        if (!pane.taskMeta && !pane.worktreeMeta && pane.titleEl) {
          const dirName = (targetCwd || '').split(/[/\\]/).filter(Boolean).pop() || 'wsl';
          pane.titleEl.textContent = `WSL (${dirName})`;
        }
        clearTimeout(readyTimer);
        clearTimeout(promoteReadyTimer);
        promoteReadyTimer = 0;
        clearTimeout(reconnectTimer);
        reconnectTimer = 0;
        intentionalExit = true;
        connectSeq++;
        shellReady = false;
        backendShellReady = false;
        closeCurrentSocket();
        await fetch('/api/pty/kill', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ sessionId: id })
        }).catch(() => {});
        if (disposed) return;
        clearPendingWriteQueue();
        term?.reset?.();
        connectShellFn?.({ isReconnect: false });
        if (!isPaneEffectivelyHidden(pane)) {
          requestAnimationFrame(() => term?.focus?.());
        }
      },
      setOutputPaused(paused) {
        const nextPaused = Boolean(paused);
        desiredOutputPaused = nextPaused;
        if (nextPaused) {
          clearPendingWriteQueue();
          if (isPaneEffectivelyHidden(pane)) {
            fastRenderer?.releaseGpuMemory?.();
          }
        }
        if (ws && ws.readyState === WebSocket.OPEN) {
          try {
            ws.send(JSON.stringify({ type: 'pause', paused: nextPaused }));
            serverOutputPaused = nextPaused;
          } catch {}
        }
      },
      refreshCanvas() {
        if (disposed || isPaneEffectivelyHidden(pane) || !term?.element) return;
        try {
          const curW = mountEl.clientWidth;
          const curH = mountEl.clientHeight;
          if (
            pane.needsFontRefit ||
            (curW >= 20 && curH >= 20 && (curW !== lastFitMountW || curH !== lastFitMountH))
          ) {
            pane.fitTerminal(false, { repaint: true });
          } else {
            ensureTermRenderAwake(false);
            if (fastRenderer?.paintViewport) {
              fastRenderer.paintViewport();
            } else {
              fastRenderer?.forceRepaint?.();
            }
          }
        } catch {}
      },
      ensureHealthyConnection({ afterWake = false, forceSync = false, repaint = afterWake } = {}) {
        if (disposed || !connectShellFn) return;
        if (!isPaneEffectivelyHidden(pane) && writeQueue.length > 0) {
          flushWriteQueue();
        }
        if (repaint && !isPaneEffectivelyHidden(pane)) {
          pane.fitTerminal(afterWake, { repaint: true });
        }
        if (!ws || ws.readyState === WebSocket.CLOSED || ws.readyState === WebSocket.CLOSING) {
          reconnectAttempts = 0;
          connectShellFn({ isReconnect: true });
          return;
        }
        if (ws.readyState === WebSocket.CONNECTING) {
          if (Date.now() - connectedAt > 4500) {
            reconnectAttempts = 0;
            connectShellFn({ isReconnect: true });
          }
          return;
        }
        if (ws.readyState === WebSocket.OPEN) {
          try {
            ws.send(JSON.stringify({ type: 'ping' }));
            if (forceSync && !isPaneEffectivelyHidden(pane)) {
              ws.send(JSON.stringify({ type: 'sync' }));
            }
          } catch {
            reconnectAttempts = 0;
            connectShellFn({ isReconnect: true });
            return;
          }
          if (!pongDeadlineTimer) {
            const expectedWs = ws;
            pongDeadlineTimer = setTimeout(() => {
              pongDeadlineTimer = 0;
              if (!disposed && ws === expectedWs) {
                reconnectAttempts = 0;
                connectShellFn({ isReconnect: true });
              }
            }, 2800);
          }
        }
      },
      hasQueuedClaudeStartup() {
        return Boolean(
          pane.pendingAutoResumeClaude ||
            pendingInputQueue.some(
              (it) => it.kind === 'cmd' && Boolean(parseClaudeShellInvocation(it.cmdLine))
            )
        );
      },
      runShellCommand(cmdLine) {
        if (!cmdLine) return;
        pane.hadUserInput = true;
        if (!hadUserInputOnConn && startupAutoCommands.length < 4) {
          startupAutoCommands.push(cmdLine);
        }
        notePaneClaudeInvocation(pane, cmdLine, {
          fromAutoResume: Boolean(pane._runningAutoResumeCmd)
        });
        if (
          shellReady &&
          ws &&
          ws.readyState === WebSocket.OPEN &&
          pendingInputQueue.length === 0
        ) {
          pane.fitTerminal();
          sendRawInput(`${cmdLine}\r`);
        } else {
          enqueuePendingInput({ kind: 'cmd', cmdLine });
          if (!ws || (ws.readyState !== WebSocket.OPEN && ws.readyState !== WebSocket.CONNECTING)) {
            pane.ensureHealthyConnection?.({ afterWake: false });
          }
        }
      },
      openSearch() {
        termSearch.open();
      },
      closeSearch() {
        termSearch.close();
      },
      fitTerminal(forceSend = false, { repaint = false, deferPtyResize = false } = {}) {
        if (
          disposed ||
          isPaneEffectivelyHidden(pane) ||
          !term ||
          (!fastRenderer && !fitAddon) ||
          !mountEl.isConnected
        ) {
          return;
        }
        const availW = mountEl.clientWidth;
        const availH = mountEl.clientHeight;
        if (availW < 20 || availH < 20) return;
        lastFitMountW = availW;
        lastFitMountH = availH;
        try {
          ensureTermRenderAwake(false);
          if (pane.needsFontRefit) {
            pane.needsFontRefit = false;
            try { term._core?._charSizeService?.measure?.(); } catch {}
            fastRenderer?.invalidateFontMetrics?.();
          }
          const prevCols = term.cols;
          const prevRows = term.rows;
          if (fastRenderer) {
            fastRenderer.syncFontMetricsIfNeeded?.();
            const dpr = fastRenderer.getDpr?.() || window.devicePixelRatio || 1;
            const devCellW = fastRenderer.dimensions?.device?.cell?.width || 9;
            const devCellH = fastRenderer.dimensions?.device?.cell?.height || 18;
            const nextCols = Math.max(2, Math.floor((Math.max(0, availW - 2) * dpr) / devCellW));
            const nextRows = Math.max(1, Math.floor((availH * dpr) / devCellH));
            if (nextCols !== prevCols || nextRows !== prevRows) {
              try { term._core?._renderService?.clear?.(); } catch {}
              term.resize(nextCols, nextRows);
            }
          } else if (fitAddon) {
            fitAddon.fit();
          }
          const resized = term.cols !== prevCols || term.rows !== prevRows;
          if (!deferPtyResize && ws && ws.readyState === WebSocket.OPEN) {
            if (forceSend || term.cols !== lastSentCols || term.rows !== lastSentRows) {
              lastSentCols = term.cols;
              lastSentRows = term.rows;
              ws.send(JSON.stringify({ type: 'resize', cols: term.cols, rows: term.rows }));
            }
          }
          if (resized || fastRenderer?.needsCanvasSync?.()) {
            fastRenderer?.forceRepaint?.();
          } else if (repaint) {
            fastRenderer?.paintViewport?.();
          }
        } catch {}
      },
      boot() {
        if (!term || term.element) return;

        // Pre-install our GPU 2D Canvas renderer during _onWillOpen so xterm's slow DomRenderer is NEVER created!
        if (term._core?._onWillOpen?.event) {
          const once = term._core._onWillOpen.event(() => {
            try { once?.dispose?.(); } catch {}
            try { fastRenderer = attachFastCanvasRenderer(term); } catch {}
          });
        }

        term.open(mountEl);
        if (!mountEl.querySelector('.mdv-fast-canvas')) {
          try { fastRenderer = attachFastCanvasRenderer(term); } catch {}
        }
        registerTerminalLinkProvider(term, () => pane);
        registerTerminalMdPathProvider(term, () => pane);

        pane.pasteText = (text) => {
          deliverPasteText(text);
        };

        pane.handleTerminalLinkActivate = (ev, openFn) => {
          if (disposed || typeof openFn !== 'function') return;
          if (ev && typeof ev.button === 'number' && ev.button !== 0) return;
          if (term?.hasSelection?.() || paneLinkGuard.hadSelectionOnDown || paneLinkGuard.moved) {
            return;
          }
          if (ev && (ev.ctrlKey || ev.metaKey)) {
            if (paneLinkGuard.openTimer) {
              clearTimeout(paneLinkGuard.openTimer);
              paneLinkGuard.openTimer = 0;
            }
            openFn();
            return;
          }
          if (ev && typeof ev.detail === 'number' && ev.detail >= 2) {
            if (paneLinkGuard.openTimer) {
              clearTimeout(paneLinkGuard.openTimer);
              paneLinkGuard.openTimer = 0;
            }
            return;
          }
          if (paneLinkGuard.openTimer) {
            clearTimeout(paneLinkGuard.openTimer);
          }
          paneLinkGuard.openTimer = setTimeout(() => {
            paneLinkGuard.openTimer = 0;
            if (!disposed && !term?.hasSelection?.()) {
              openFn();
            }
          }, 190);
        };

        // Right-click in terminal: copy active selection (including links!) and clear it, or paste clipboard when nothing is selected.
        // Also track left-click selection/focus/drag/double-click state so selecting or copying links never misfires link navigation!
        let pendingRightClickSelection = '';
        const clearXtermPendingMouseDownLink = () => {
          try {
            if (term?._core?._linkifier2) {
              term._core._linkifier2._mouseDownLink = undefined;
            }
          } catch {}
        };
        const handleRightDownGuard = (ev) => {
          if (paneLinkGuard.openTimer) {
            clearTimeout(paneLinkGuard.openTimer);
            paneLinkGuard.openTimer = 0;
          }
          const curSel = term.hasSelection() ? term.getSelection() : '';
          if (curSel) {
            pendingRightClickSelection = curSel;
          }
          clearXtermPendingMouseDownLink();
          if (focusZone !== 'terminal' || focusedTermPaneId !== id) {
            setFocusZone('terminal', id, false);
          }
          ev.preventDefault();
          ev.stopPropagation();
        };
        wrapEl.addEventListener(
          'pointerdown',
          (ev) => {
            if (ev.button === 2) {
              handleRightDownGuard(ev);
              return;
            }
            if (ev.button === 0) {
              paneLinkGuard.wasFocusedOnDown = focusZone === 'terminal' && focusedTermPaneId === id;
              paneLinkGuard.hadSelectionOnDown =
                (typeof ev.detail === 'number' && ev.detail >= 2) || Boolean(term.hasSelection());
              paneLinkGuard.pointerDownRecordedAt = Date.now();
              paneLinkGuard.downX = ev.clientX;
              paneLinkGuard.downY = ev.clientY;
              paneLinkGuard.moved = false;
              if (paneLinkGuard.openTimer) {
                clearTimeout(paneLinkGuard.openTimer);
                paneLinkGuard.openTimer = 0;
              }
            }
          },
          true
        );
        wrapEl.addEventListener(
          'mousedown',
          (ev) => {
            if (ev.button === 2) {
              handleRightDownGuard(ev);
              return;
            }
            if (ev.button === 0) {
              if (paneLinkGuard.openTimer) {
                clearTimeout(paneLinkGuard.openTimer);
                paneLinkGuard.openTimer = 0;
              }
              const freshPointerDown = Date.now() - paneLinkGuard.pointerDownRecordedAt < 80;
              if (!freshPointerDown) {
                paneLinkGuard.wasFocusedOnDown = focusZone === 'terminal' && focusedTermPaneId === id;
                paneLinkGuard.downX = ev.clientX;
                paneLinkGuard.downY = ev.clientY;
                paneLinkGuard.moved = false;
              }
              if ((typeof ev.detail === 'number' && ev.detail >= 2) || term.hasSelection()) {
                paneLinkGuard.hadSelectionOnDown = true;
              } else if (!freshPointerDown) {
                paneLinkGuard.hadSelectionOnDown = false;
              }
            }
          },
          true
        );
        wrapEl.addEventListener(
          'mousemove',
          (ev) => {
            if (!paneLinkGuard.moved && (ev.buttons & 1)) {
              if (Math.hypot(ev.clientX - paneLinkGuard.downX, ev.clientY - paneLinkGuard.downY) > 8) {
                paneLinkGuard.moved = true;
              }
            }
          },
          true
        );
        wrapEl.addEventListener(
          'pointerup',
          (ev) => {
            if (ev.button !== 2) return;
            clearXtermPendingMouseDownLink();
            ev.preventDefault();
            ev.stopPropagation();
          },
          true
        );
        wrapEl.addEventListener(
          'mouseup',
          (ev) => {
            if (ev.button !== 2) return;
            clearXtermPendingMouseDownLink();
            ev.preventDefault();
            ev.stopPropagation();
          },
          true
        );
        wrapEl.addEventListener(
          'contextmenu',
          async (ev) => {
            ev.preventDefault();
            ev.stopPropagation();
            if (disposed || !term) return;
            if (paneLinkGuard.openTimer) {
              clearTimeout(paneLinkGuard.openTimer);
              paneLinkGuard.openTimer = 0;
            }
            clearXtermPendingMouseDownLink();
            const selectedText =
              (term.hasSelection() ? term.getSelection() : '') || pendingRightClickSelection;
            pendingRightClickSelection = '';
            if (focusZone !== 'terminal' || focusedTermPaneId !== id) {
              setFocusZone('terminal', id, true);
            } else {
              term.focus();
            }
            if (selectedText) {
              await copyTextToClipboard(selectedText);
              term.clearSelection();
            } else {
              const clipText = await readTextFromClipboard();
              if (clipText && !disposed) {
                deliverPasteText(clipText);
              }
            }
          },
          true
        );

        // Native OS/browser `paste` fast-path (~0.1ms direct from Chromium/WebKit `clipboardData`!):
        // 1) Always intercept & prevent xterm's default paste handler so paste is routed uniformly through
        //    `deliverPasteText` (bracketed paste, pre-prompt startup queue, and zero double-paste),
        // 2) Dedupe any browser-generated `paste` right after programmatic shortcut paste (< 80ms),
        // 3) When triggered by `Ctrl+V` with non-text clipboard (e.g. screenshot for Claude Code), emit `\x16`.
        wrapEl.addEventListener(
          'paste',
          (ev) => {
            if (disposed) return;
            ev.preventDefault();
            ev.stopPropagation();
            const wasCtrlV = awaitingNativeCtrlVPaste;
            const wasFlyout = awaitingFromFlyout;
            awaitingNativeCtrlVPaste = false;
            awaitingFromFlyout = false;
            if (nativeCtrlVPasteFallbackTimer) {
              clearTimeout(nativeCtrlVPasteFallbackTimer);
              nativeCtrlVPasteFallbackTimer = 0;
            }
            if (Date.now() - lastProgrammaticPasteAt < 80) {
              return;
            }
            const pasted = ev.clipboardData?.getData('text/plain') ?? '';
            if (pasted) {
              deliverPasteText(pasted);
            } else if (wasCtrlV && !wasFlyout) {
              deliverUserKeystroke('\x16');
            }
          },
          true
        );

        let lastMacOptionEnterAt = 0;
        wrapEl.addEventListener(
          'beforeinput',
          (ev) => {
            if (disposed || !isMacPlatform) return;
            if (
              Date.now() - lastMacOptionEnterAt < 120 &&
              (ev.inputType === 'insertLineBreak' ||
                ev.inputType === 'insertParagraph' ||
                (ev.inputType === 'insertText' && (ev.data === '\n' || ev.data === '\r')))
            ) {
              ev.preventDefault();
              ev.stopPropagation();
              if (term?.textarea) term.textarea.value = '';
            }
          },
          true
        );

        // Pass app-level spatial & split shortcuts cleanly out of xterm
        term.attachCustomKeyEventHandler((ev) => {
          if (isBrowserPickerOpen()) return false;
          const isSearchCombo =
            ev.shiftKey &&
            !ev.altKey &&
            (ev.code === 'KeyF' || ev.key === 'F' || ev.key === 'f') &&
            (isMacPlatform ? ev.metaKey && !ev.ctrlKey : ev.ctrlKey && !ev.metaKey);
          if (isSearchCombo) {
            if (ev.type === 'keydown') {
              ev.preventDefault();
              ev.stopPropagation();
              pane.openSearch();
            }
            return false;
          }
          const isAltGraph = Boolean(ev.getModifierState && ev.getModifierState('AltGraph'));
          if (!ev.altKey && !ev.ctrlKey && !ev.metaKey && !isAltGraph) {
            return true;
          }
          const kLow = ev.key ? ev.key.toLowerCase() : '';

          if (isMacPlatform) {
            // macOS editable terminal line & word navigation:
            //   Cmd + Left / Right => Start / End of editable prompt line (\x01 / \x05)
            //   Cmd + Backspace    => Delete to start of line (\x15)
            //   Opt + Left / Right => Backward / Forward one word (\x1bb / \x1bf)
            //   Opt + Backspace    => Delete previous word (\x17)
            if (ev.metaKey && !ev.ctrlKey && !ev.altKey && !ev.shiftKey) {
              if (ev.code === 'ArrowLeft') {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  deliverUserKeystroke('\x01');
                }
                return false;
              }
              if (ev.code === 'ArrowRight') {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  deliverUserKeystroke('\x05');
                }
                return false;
              }
              if (ev.code === 'Backspace') {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  deliverUserKeystroke('\x15');
                }
                return false;
              }
            }
            if (ev.altKey && !ev.ctrlKey && !ev.metaKey && !ev.shiftKey) {
              // Opt + Enter => newline without submitting (\x1b\r), blocking xterm's Mac _isThirdLevelShift keypress \r double-fire!
              if (
                ev.code === 'Enter' ||
                ev.code === 'NumpadEnter' ||
                ev.key === 'Enter' ||
                ev.keyCode === 13
              ) {
                ev.preventDefault();
                ev.stopPropagation();
                if (ev.type === 'keydown') {
                  lastMacOptionEnterAt = Date.now();
                  if (term.textarea) term.textarea.value = '';
                  deliverUserKeystroke('\x1b\r');
                }
                return false;
              }
              if (ev.code === 'ArrowLeft') {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  deliverUserKeystroke('\x1bb');
                }
                return false;
              }
              if (ev.code === 'ArrowRight') {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  deliverUserKeystroke('\x1bf');
                }
                return false;
              }
              if (ev.code === 'Backspace') {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  deliverUserKeystroke('\x17');
                }
                return false;
              }
              // Let all other Option+key combinations (@, |, #, ~, [, ], {, }) type naturally on Mac!
              return true;
            }
            if (ev.ctrlKey && !ev.metaKey && !ev.altKey && ev.code === 'Tab') {
              return false;
            }
            if (ev.metaKey && !ev.ctrlKey) {
              if (
                ev.altKey &&
                !ev.shiftKey &&
                ['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(ev.code)
              ) {
                return false;
              }
              if (!ev.altKey) {
                if (!ev.shiftKey && (ev.code === 'KeyC' || kLow === 'c')) {
                  if (term.hasSelection()) {
                    if (ev.type === 'keydown') {
                      copyTextToClipboard(term.getSelection());
                      term.clearSelection();
                    }
                  }
                  return false;
                }
                if (!ev.shiftKey && (ev.code === 'KeyV' || kLow === 'v')) {
                  if (ev.type === 'keydown') {
                    ev.preventDefault();
                    ev.stopPropagation();
                    readTextFromClipboard().then((txt) => {
                      if (txt && !disposed) deliverPasteText(txt);
                    });
                  }
                  return false;
                }
                if (!ev.shiftKey && (ev.code === 'KeyK' || kLow === 'k')) {
                  if (ev.type === 'keydown') {
                    term.clear();
                  }
                  return false;
                }
                if (!ev.shiftKey && (ev.code === 'KeyA' || kLow === 'a')) {
                  if (ev.type === 'keydown') {
                    term.selectAll();
                  }
                  return false;
                }
                if (
                  !ev.shiftKey &&
                  [
                    'KeyQ',
                    'KeyN',
                    'KeyD',
                    'KeyR',
                    'KeyE',
                    'KeyT',
                    'KeyW',
                    'Enter',
                    'Digit1',
                    'Digit2',
                    'Digit3',
                    'KeyO',
                    'KeyB',
                    'KeyL',
                    'KeyP',
                    'KeyF',
                    'Comma',
                    'Slash',
                    'BracketLeft',
                    'BracketRight',
                    'Equal',
                    'Minus',
                    'Digit0',
                    'NumpadAdd',
                    'NumpadSubtract',
                    'Numpad0'
                  ].includes(ev.code)
                ) {
                  return false;
                }
                if (
                  ev.shiftKey &&
                  [
                    'KeyD',
                    'KeyT',
                    'KeyW',
                    'KeyX',
                    'BracketLeft',
                    'BracketRight',
                    'Equal'
                  ].includes(ev.code)
                ) {
                  return false;
                }
              }
            }
            return true;
          }

          const isCtrlAlt = (ev.ctrlKey && ev.altKey && !ev.metaKey) || (isAltGraph && !ev.metaKey);
          if (
            isCtrlAlt &&
            (['KeyR', 'KeyD', 'KeyT', 'KeyB', 'KeyW'].includes(ev.code) ||
              ['r', 'd', 't', 'b', 'w'].includes(kLow))
          ) {
            return false;
          }
          if (
            ev.altKey &&
            ev.shiftKey &&
            !ev.ctrlKey &&
            (['KeyR', 'KeyD', 'KeyW', 'KeyH', 'KeyJ', 'KeyK', 'KeyL', 'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown'].includes(ev.code) ||
              ['r', 'd', 'w', 'h', 'j', 'k', 'l'].includes(kLow))
          ) {
            return false;
          }
          if (ev.ctrlKey && !ev.altKey && !ev.metaKey && ev.code === 'Tab') {
            return false;
          }
          if (
            ev.altKey &&
            !ev.ctrlKey &&
            !ev.shiftKey &&
            !ev.metaKey &&
            !isAltGraph &&
            ['ArrowLeft', 'ArrowDown', 'ArrowUp', 'ArrowRight', 'Digit1', 'Digit2', 'Digit3', 'KeyM', 'KeyT', 'KeyB', 'BracketLeft', 'BracketRight'].includes(ev.code)
          ) {
            return false;
          }
          if (ev.type === 'keyup' && (ev.code === 'KeyC' || kLow === 'c' || ev.key === 'Control')) {
            if (suppressCtrlCUntilKeyUp) {
              suppressCtrlCUntilKeyUp = false;
              return false;
            }
          }
          if (ev.ctrlKey && eShiftOrCopy(ev)) {
            if (
              ev.code === 'KeyW' ||
              kLow === 'w' ||
              ev.code === 'KeyX' ||
              kLow === 'x' ||
              ev.code === 'KeyT' ||
              kLow === 't'
            ) {
              return false;
            }
            if (ev.code === 'KeyC' || kLow === 'c') {
              const sel =
                (term.hasSelection() ? term.getSelection() : '') ||
                (window.getSelection?.()?.toString?.() || '');
              if (sel) {
                if (ev.type === 'keydown') {
                  ev.preventDefault();
                  ev.stopPropagation();
                  copyTextToClipboard(sel);
                  if (term.hasSelection()) term.clearSelection();
                }
                return false;
              }
            }
            if (ev.code === 'KeyV' || kLow === 'v') {
              if (ev.type === 'keydown') {
                ev.preventDefault();
                ev.stopPropagation();
                readTextFromClipboard().then((txt) => {
                  if (txt && !disposed) deliverPasteText(txt);
                });
              }
              return false;
            }
          }
          // Smart `Ctrl+C` (Windows / Linux):
          // Copy active terminal selection (or active DOM selection) when text is selected,
          // and send `\x03` (`SIGINT` cancel) ONLY when nothing is selected!
          if (
            ev.ctrlKey &&
            !ev.shiftKey &&
            !ev.altKey &&
            !ev.metaKey &&
            !isAltGraph &&
            (ev.code === 'KeyC' || kLow === 'c')
          ) {
            if (suppressCtrlCUntilKeyUp) {
              ev.preventDefault();
              ev.stopPropagation();
              return false;
            }
            const termSel = term.hasSelection() ? term.getSelection() : '';
            const domSel = !termSel ? (window.getSelection?.()?.toString?.() || '') : '';
            if (termSel || domSel) {
              if (ev.type === 'keydown') {
                suppressCtrlCUntilKeyUp = true;
                ev.preventDefault();
                ev.stopPropagation();
                copyTextToClipboard(termSel || domSel);
                if (termSel) {
                  term.clearSelection();
                } else {
                  try { window.getSelection?.()?.removeAllRanges?.(); } catch {}
                }
              }
              return false;
            }
          }
          // Windows `Win+V` (Clipboard History) & standard Windows `Ctrl+V` paste:
          // Do NOT `preventDefault()` on `keydown` so Chromium/WebView2 dispatches its instant (<0.2ms)
          // native `paste` event with `clipboardData`! A 55ms fallback handles non-browser/synthetic hosts.
          if (
            isWindowsPlatform &&
            ev.ctrlKey &&
            !ev.shiftKey &&
            !ev.altKey &&
            !ev.metaKey &&
            !isAltGraph &&
            (ev.code === 'KeyV' || kLow === 'v')
          ) {
            const inAlt = term.buffer?.active?.type === 'alternate';
            const now = Date.now();
            const justReturnedFromFlyout =
              now - lastWindowFocusAt < 950 ||
              (lastWindowBlurAt > 0 && now - lastWindowBlurAt < 1200);
            if (!inAlt || justReturnedFromFlyout) {
              if (ev.type === 'keydown') {
                ev.stopPropagation();
                awaitingNativeCtrlVPaste = true;
                awaitingFromFlyout = justReturnedFromFlyout;
                if (nativeCtrlVPasteFallbackTimer) {
                  clearTimeout(nativeCtrlVPasteFallbackTimer);
                }
                nativeCtrlVPasteFallbackTimer = setTimeout(() => {
                  nativeCtrlVPasteFallbackTimer = 0;
                  if (!awaitingNativeCtrlVPaste || disposed) return;
                  const fromFlyout = awaitingFromFlyout;
                  awaitingNativeCtrlVPaste = false;
                  awaitingFromFlyout = false;
                  if (Date.now() - lastProgrammaticPasteAt < 80) return;
                  readTextFromClipboard().then((txt) => {
                    if (disposed || Date.now() - lastProgrammaticPasteAt < 80) return;
                    if (txt) {
                      deliverPasteText(txt);
                    } else if (!fromFlyout) {
                      deliverUserKeystroke('\x16');
                    }
                  });
                }, 55);
              }
              return false;
            }
          }
          return true;
        });

        function eShiftOrCopy(ev) {
          return Boolean(ev.shiftKey && !ev.altKey && !ev.metaKey);
        }

        const connectShell = ({ isReconnect = false } = {}) => {
          if (disposed) return;
          clearTimeout(reconnectTimer);
          reconnectTimer = 0;
          closeCurrentSocket();

          if (!isPaneEffectivelyHidden(pane)) {
            pane.fitTerminal();
          }
          const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
          const qp = new URLSearchParams({
            session_id: id,
            cwd: targetCwd,
            cols: String(term.cols),
            rows: String(term.rows)
          });
          if (pane.dedicatedInstabox && pane.instabox) {
            qp.set('instabox', pane.instabox);
            if (pane.remoteCwd) {
              qp.set('remote_cwd', pane.remoteCwd);
            }
          } else if (pane.wslDistro) {
            qp.set('wsl_distro', pane.wslDistro);
          }
          const initialPaused = isPaneEffectivelyHidden(pane);
          desiredOutputPaused = initialPaused;
          serverOutputPaused = initialPaused;
          if (initialPaused) qp.set('paused', '1');
          const curTaskMeta = pane.taskMeta || taskMeta;
          if (curTaskMeta?.id) qp.set('task_id', curTaskMeta.id);
          if (curTaskMeta?.code) qp.set('task_code', curTaskMeta.code);
          if (curTaskMeta?.name) qp.set('task_name', curTaskMeta.name);
          if (curTaskMeta?.url) qp.set('task_url', curTaskMeta.url);
          if (curTaskMeta?.status) qp.set('task_status', curTaskMeta.status);
          if (curTaskMeta?.statusColor) qp.set('task_status_color', curTaskMeta.statusColor);

          const mySeq = ++connectSeq;
          const wsUrl = `${proto}//${location.host}/ws/pty?${qp.toString()}`;
          intentionalExit = false;
          shellReady = false;
          backendShellReady = false;
          promoteWaitStartedAt = 0;
          resizeSettledForConn = false;
          lastNonReplayOutputAt = 0;
          expectingReplayBinary = false;
          lastSentCols = term.cols;
          lastSentRows = term.rows;
          connectedAt = Date.now();
          hadUserInputOnConn = false;
          clearTimeout(readyTimer);
          clearTimeout(promoteReadyTimer);
          promoteReadyTimer = 0;

          let socket;
          try {
            socket = new WebSocket(wsUrl);
            socket.binaryType = 'arraybuffer';
          } catch {
            const delay = Math.min(2500, 220 * Math.pow(2, Math.min(reconnectAttempts, 4)));
            reconnectAttempts++;
            reconnectTimer = setTimeout(() => {
              reconnectTimer = 0;
              connectShell({ isReconnect: true });
            }, delay);
            return;
          }
          ws = socket;

          socket.onopen = () => {
            if (mySeq !== connectSeq || disposed) return;
            reconnectAttempts = 0;
            const wantPaused =
              desiredOutputPaused !== null ? desiredOutputPaused : isPaneEffectivelyHidden(pane);
            if (wantPaused !== serverOutputPaused) {
              try {
                socket.send(JSON.stringify({ type: 'pause', paused: Boolean(wantPaused) }));
                serverOutputPaused = Boolean(wantPaused);
              } catch {}
            }
            if (!hasQueuedStartupCmdOrPaste() || isBufferAwaitingInteractiveStartup()) {
              flushRawPendingInputOnly();
            }
            // Safety ceiling ONLY if a custom shell emits neither OSC nor visible prompt bytes;
            // never promote while `.bashrc`/`.zshrc` is waiting on an interactive prompt (`keychain` / `ssh-add`)!
            const safetyTimeoutMs = 15000;
            const armReadySafetyTimer = (delayMs) => {
              clearTimeout(readyTimer);
              readyTimer = setTimeout(() => {
                if (mySeq !== connectSeq || disposed || shellReady) return;
                if (isBufferAwaitingInteractiveStartup()) {
                  armReadySafetyTimer(5000);
                  return;
                }
                backendShellReady = true;
                schedulePromoteShellReady(0);
              }, delayMs);
            };
            armReadySafetyTimer(safetyTimeoutMs);
          };

          let ibxScanTimer = null;
          let taskMentionScanTimer = null;
          const isInAltScreen = () => term?.buffer?.active?.type === 'alternate';
          const scheduleIbxBufferScan = (delayMs = 240) => {
            if (
              pane.dedicatedInstabox ||
              (pane.claudeState !== 'none' && !pane.instabox) ||
              ibxScanTimer ||
              isInAltScreen()
            ) {
              return;
            }
            ibxScanTimer = setTimeout(() => {
              ibxScanTimer = null;
              if (!disposed && mySeq === connectSeq && !isInAltScreen()) {
                scanXtermBufferForInstabox(pane, socket);
              }
            }, delayMs);
          };
          const scheduleTaskMentionBufferScan = (delayMs = 580) => {
            if (pane.taskMeta || pane.worktreeMeta || !hadUserInputOnConn || taskMentionScanTimer || isInAltScreen()) {
              return;
            }
            taskMentionScanTimer = setTimeout(() => {
              taskMentionScanTimer = null;
              if (!disposed && mySeq === connectSeq && activeReplayWrites === 0 && !isInAltScreen()) {
                scanXtermBufferForTaskMention(pane);
              }
            }, delayMs);
          };

          socket.onmessage = (ev) => {
            if (mySeq !== connectSeq || disposed) return;
            if (pongDeadlineTimer) {
              clearTimeout(pongDeadlineTimer);
              pongDeadlineTimer = 0;
            }
            if (ev.data instanceof ArrayBuffer) {
              const isReplay = expectingReplayBinary;
              expectingReplayBinary = false;
              if (!isReplay) {
                lastNonReplayOutputAt = Date.now();
              }
              enqueuePtyOutput(ev.data, isReplay);
              if (!isInAltScreen()) {
                scheduleIbxBufferScan(240);
                if (!isReplay) {
                  scheduleTaskMentionBufferScan(580);
                }
              }
              if (!shellReady && backendShellReady && activeReplayWrites === 0) {
                schedulePromoteShellReady(0);
              }
            } else if (typeof ev.data === 'string') {
              try {
                const msg = JSON.parse(ev.data);
                if (msg.type === 'pong') {
                  return;
                }
                if (msg.type === 'ready') {
                  if (isReconnect && msg.hasReplay) {
                    clearPendingWriteQueue();
                    term.reset();
                  }
                  expectingReplayBinary = Boolean(msg.hasReplay);
                  if (msg.wslDistro && !pane.dedicatedInstabox) {
                    const prevWsl = pane.wslDistro;
                    pane.wslDistro = msg.wslDistro;
                    if (pane.wslBadgeEl) {
                      pane.wslBadgeEl.textContent = msg.wslDistro;
                      pane.wslBadgeEl.title = `Instancia WSL: ${msg.wslDistro} (clic para cambiar)`;
                    }
                    syncWslTopbarLabel();
                    if (prevWsl !== msg.wslDistro) {
                      scheduleSaveWorkspaceState();
                    }
                  }
                  if (msg.reattached && !msg.claudeActive) {
                    pane.pendingAutoResumeClaude = null;
                    pane.claudeAutoResumeGraceUntil = 0;
                  }
                  if (msg.claudeState || typeof msg.claudeActive === 'boolean') {
                    setPaneClaudeState(pane, msg.claudeState || 'none', msg.claudeActive);
                  }
                  if (msg.taskMeta?.id && !pane.taskMeta && !pane.worktreeMeta) {
                    const existingTask = findClickUpTaskById(msg.taskMeta.id) || {
                      id: msg.taskMeta.id,
                      customId: msg.taskMeta.code?.replace(/^#/, '') || '',
                      name: msg.taskMeta.name || msg.taskMeta.code || `#${msg.taskMeta.id}`,
                      url: msg.taskMeta.url || '',
                      status: msg.taskMeta.status || '',
                      statusColor: msg.taskMeta.statusColor || ''
                    };
                    associateExistingPaneWithTask(pane, existingTask);
                  }
                  if (msg.cwd) {
                    updateTerminalLiveCwd(pane, msg.cwd, {
                      instabox: msg.instabox,
                      remotePath: msg.remotePath
                    });
                  }
                  if (pane.pendingAutoResumeClaude) {
                    const autoRes = pane.pendingAutoResumeClaude;
                    pane.pendingAutoResumeClaude = null;
                    if (!msg.reattached && !isReconnect && !pane.dedicatedInstabox) {
                      triggerAutoResumeClaudeForPane(pane, autoRes);
                    }
                  }
                  if (msg.reattached || msg.shellReady) {
                    clearTimeout(readyTimer);
                    readyTimer = null;
                    backendShellReady = true;
                    if (!isPaneEffectivelyHidden(pane)) {
                      requestAnimationFrame(() => {
                        if (disposed || mySeq !== connectSeq) return;
                        pane.fitTerminal(Boolean(msg.reattached || isReconnect), {
                          repaint: !msg.hasReplay
                        });
                        schedulePromoteShellReady(0);
                      });
                    } else {
                      schedulePromoteShellReady(0);
                    }
                  } else if (!isPaneEffectivelyHidden(pane)) {
                    requestAnimationFrame(() => {
                      if (disposed || mySeq !== connectSeq) return;
                      pane.fitTerminal(true);
                    });
                  }
                } else if (msg.type === 'shell_ready') {
                  clearTimeout(readyTimer);
                  readyTimer = null;
                  backendShellReady = true;
                  schedulePromoteShellReady(0);
                } else if (msg.type === 'sync_reset') {
                  clearPendingWriteQueue();
                  expectingReplayBinary = Boolean(msg.hasReplay);
                  if (msg.hasReplay) {
                    term.reset();
                  } else if (!isPaneEffectivelyHidden(pane)) {
                    pane.refreshCanvas();
                  }
                } else if (msg.type === 'claude_state') {
                  if (
                    msg.state === 'none' &&
                    !msg.claudeActive &&
                    (workspaceStateFrozenForRestart || isInstallingUpdate || nativeCloseFlushing)
                  ) {
                    return;
                  }
                  setPaneClaudeState(pane, msg.state, msg.claudeActive);
                } else if (msg.type === 'cwd') {
                  if (msg.cwd) {
                    updateTerminalLiveCwd(pane, msg.cwd, {
                      instabox: msg.instabox,
                      remotePath: msg.remotePath
                    });
                  }
                } else if (msg.type === 'exit') {
                  if (workspaceStateFrozenForRestart || isInstallingUpdate || nativeCloseFlushing) {
                    intentionalExit = true;
                    return;
                  }
                  // Guard against instant startup failure (e.g. deleted worktree CWD passed to `wsl.exe --cd`):
                  // retry automatically in safe Home (~) instead of closing the ClickUp/split terminal!
                  const diedOnLaunch =
                    !hadUserInputOnConn &&
                    !retriedFallbackCwd &&
                    Date.now() - connectedAt < 1600 &&
                    Boolean(targetCwd || pane.dedicatedInstabox);
                  if (diedOnLaunch) {
                    window.__mdvLogClientError?.(
                      'PTY_DIED_ON_LAUNCH_FALLBACK',
                      'Initial terminal directory exited immediately; falling back to Home (~)',
                      {
                        paneId: id,
                        failedCwd: targetCwd,
                        wslDistro: pane.wslDistro || '',
                        dedicatedInstabox: Boolean(pane.dedicatedInstabox)
                      },
                      'WARN'
                    );
                    intentionalExit = true;
                    retriedFallbackCwd = true;
                    targetCwd = '';
                    pane.cwd = '';
                    pane.liveCwd = '';
                    pane.dedicatedInstabox = false;
                    pane.instabox = null;
                    pane.remoteCwd = '';
                    if (pane.ibxBadgeEl) pane.ibxBadgeEl.hidden = true;
                    const hasQueuedCmd = pendingInputQueue.some((it) => it.kind === 'cmd');
                    if (!hasQueuedCmd && startupAutoCommands.length > 0) {
                      for (const cmdLine of startupAutoCommands) {
                        enqueuePendingInput({ kind: 'cmd', cmdLine });
                      }
                    }
                    fetch('/api/pty/kill', {
                      method: 'POST',
                      headers: { 'Content-Type': 'application/json' },
                      body: JSON.stringify({ sessionId: id })
                    }).catch(() => {});
                    clearPendingWriteQueue();
                    term.reset();
                    term.writeln(
                      '\x1b[33m[mdv] El directorio inicial ya no existe; abriendo terminal en Home (~)...\x1b[0m'
                    );
                    connectShell({ isReconnect: false });
                    return;
                  }

                  intentionalExit = true;
                  if (pane.taskMeta || taskMeta || termPanes.size > 1 || workspaceTabs.length > 1) {
                    closeTerminalPane(id);
                  } else {
                    if (pane.dedicatedInstabox) {
                      pane.dedicatedInstabox = false;
                      pane.instabox = null;
                      pane.remoteCwd = '';
                      pane.wslDistro = resolveCurrentWslDistro();
                      if (pane.ibxBadgeEl) pane.ibxBadgeEl.hidden = true;
                      if (pane.wslBadgeEl && pane.wslDistro) {
                        pane.wslBadgeEl.textContent = pane.wslDistro;
                      }
                      syncWslTopbarLabel();
                    }
                    fetch('/api/pty/kill', {
                      method: 'POST',
                      headers: { 'Content-Type': 'application/json' },
                      body: JSON.stringify({ sessionId: id })
                    }).catch(() => {});
                    clearPendingWriteQueue();
                    term.reset();
                    connectShell({ isReconnect: false });
                  }
                }
              } catch {}
            }
          };

          socket.onerror = () => {
            // `onclose` runs right after `onerror` and schedules automatic reconnect
          };

          socket.onclose = (ev) => {
            if (mySeq !== connectSeq || disposed || intentionalExit) return;
            if (
              !workspaceStateFrozenForRestart &&
              !isInstallingUpdate &&
              !nativeCloseFlushing &&
              reconnectAttempts === 0 &&
              ev &&
              ev.code !== 1000 &&
              ev.code !== 1001 &&
              ev.code !== 1005
            ) {
              window.__mdvLogClientError?.(
                'PTY_WS_ABNORMAL_CLOSE',
                `PTY WebSocket closed unexpectedly (code=${ev.code})`,
                {
                  paneId: id,
                  code: ev.code,
                  reason: ev.reason || '',
                  wasClean: Boolean(ev.wasClean),
                  uptimeMs: Date.now() - connectedAt,
                  cwd: pane.liveCwd || targetCwd || ''
                },
                'WARN'
              );
            }
            clearTimeout(readyTimer);
            clearTimeout(promoteReadyTimer);
            promoteReadyTimer = 0;
            clearTimeout(ibxScanTimer);
            if (pongDeadlineTimer) {
              clearTimeout(pongDeadlineTimer);
              pongDeadlineTimer = 0;
            }
            shellReady = false;
            backendShellReady = false;
            const delay = Math.min(2500, 180 * Math.pow(2, Math.min(reconnectAttempts, 4)));
            reconnectAttempts++;
            reconnectTimer = setTimeout(() => {
              reconnectTimer = 0;
              connectShell({ isReconnect: true });
            }, delay);
          };
        };

        connectShellFn = connectShell;
        connectShell({ isReconnect: false });

        ensureTerminalFontLoaded(currentTermFontKey, termPx);

        // Send raw UTF-8 binary frames on every keystroke (0 JSON stringify/parse overhead!)
        let userInputTaskBuf = '';
        let userInputTaskTimer = 0;
        term.onData((data) => {
          if (activeReplayWrites > 0 && isSyntheticTerminalQueryReply(data)) {
            return;
          }
          // Live terminal capability/CPR queries (`\x1b[6n`, `\x1b[c`) emitted by Zsh/p10k/Fish during boot
          // must be answered immediately without waiting for `shellReady` so shell startup never stalls!
          if (isSyntheticTerminalQueryReply(data)) {
            sendRawInput(data);
            return;
          }
          hadUserInputOnConn = true;
          pane.hadUserInput = true;
          if (!ws || (ws.readyState !== WebSocket.OPEN && ws.readyState !== WebSocket.CONNECTING)) {
            pane.ensureHealthyConnection({ afterWake: false });
          }
          if (!shellReady && data === '\x03') {
            for (let i = pendingInputQueue.length - 1; i >= 0; i--) {
              if (pendingInputQueue[i].kind !== 'cmd') {
                pendingInputQueue.splice(i, 1);
              }
            }
            if (ws && ws.readyState === WebSocket.OPEN) {
              sendRawInput(data);
            } else {
              enqueuePendingInput({ kind: 'raw', data });
            }
          } else if (
            !ws ||
            ws.readyState !== WebSocket.OPEN ||
            (!isBufferAwaitingInteractiveStartup() &&
              ((!shellReady && hasQueuedStartupCmdOrPaste()) ||
                (pendingInputQueue.length > 0 && !flushingPendingInput)))
          ) {
            enqueuePendingInput({ kind: 'raw', data });
          } else {
            sendRawInput(data);
          }

          if (data && term.buffer?.active?.type !== 'alternate' && !pane.claudeActive) {
            const cleanChunk = data.replace(/\x1b\[20[01]~/g, '');
            if (cleanChunk.charCodeAt(0) !== 0x1b) {
              for (let i = 0; i < cleanChunk.length; i++) {
                const code = cleanChunk.charCodeAt(i);
                if (code === 0x7f || code === 0x08) {
                  userInputTaskBuf = userInputTaskBuf.slice(0, -1);
                } else if (code === 0x03 || code === 0x15) {
                  userInputTaskBuf = '';
                } else if (code === 0x0d || code === 0x0a) {
                  const snapshot = userInputTaskBuf.trim();
                  userInputTaskBuf = '';
                  if (snapshot.length >= 3) {
                    clearTimeout(userInputTaskTimer);
                    userInputTaskTimer = 0;
                    notePaneClaudeInvocation(pane, snapshot);
                    if (!pane.taskMeta && !pane.worktreeMeta) {
                      inspectTextForPaneTaskMention(pane, snapshot, { fromUserInput: true });
                    }
                  }
                } else if (code >= 0x20) {
                  userInputTaskBuf += cleanChunk[i];
                  if (userInputTaskBuf.length > 512) {
                    userInputTaskBuf = userInputTaskBuf.slice(-384);
                  }
                }
              }
              if (!pane.taskMeta && !pane.worktreeMeta && userInputTaskBuf.length >= 3) {
                clearTimeout(userInputTaskTimer);
                const delay = cleanChunk.length >= 5 ? 180 : 720;
                userInputTaskTimer = setTimeout(() => {
                  userInputTaskTimer = 0;
                  if (!disposed && !pane.taskMeta && !pane.worktreeMeta && userInputTaskBuf.trim().length >= 3) {
                    inspectTextForPaneTaskMention(pane, userInputTaskBuf, { fromUserInput: true });
                  }
                }, delay);
              }
            }
          } else if (
            data &&
            (data.includes('\r') || data.includes('\n')) &&
            (term.buffer?.active?.type === 'alternate' ||
              pane.claudeActive ||
              pane.claudeState !== 'none')
          ) {
            userInputTaskBuf = '';
            if (!pane.claudeWatchSince) {
              pane.claudeWatchSince = Date.now() - 800;
            }
            if ((pane.claudeActive || pane.claudeState !== 'none') && !pane.resumedClaudeSessionId) {
              schedulePaneClaudeSessionIdTrack(pane, [750, 2400, 5500]);
            }
            if (!pane.taskMeta && !pane.worktreeMeta) {
              schedulePaneClaudeSessionProbe(pane, [650, 2000]);
            }
          }
        });

        term.onTitleChange((newTitle) => {
          pane.lastOscTitle = String(newTitle || '');
          if (!pane.taskMeta && !pane.worktreeMeta && titleEl && newTitle && titleEl.textContent !== newTitle) {
            pane.hasCustomOscTitle = true;
            titleEl.textContent = newTitle;
          }
          if (
            newTitle &&
            (pane.claudeActive || pane.claudeState !== 'none' || pane.claudeWatchSince > 0)
          ) {
            const cleanedOsc = cleanClaudeTabTitle(newTitle);
            if (cleanedOsc && pane.claudeSessionTitle !== cleanedOsc) {
              pane.claudeSessionTitle = cleanedOsc;
              renderWorkspaceTabBar();
            }
            if (!pane.resumedClaudeSessionId) {
              schedulePaneClaudeSessionIdTrack(pane, [280, 1500]);
            }
            if (!pane.taskMeta && !pane.worktreeMeta) {
              schedulePaneClaudeSessionProbe(pane, [260]);
            }
          }
        });

        resizeObserver = new ResizeObserver(() => {
          if (
            isDraggingSplit ||
            isPaneEffectivelyHidden(pane) ||
            (zoomedTermPaneId && zoomedTermPaneId !== id)
          ) {
            return;
          }
          if (resizeRaf) cancelAnimationFrame(resizeRaf);
          resizeRaf = requestAnimationFrame(() => {
            resizeRaf = 0;
            // With warm 2048x2048 Glyph Sprite Atlas preservation, `{ repaint: true }` costs ~0.2ms
            // and guarantees DOM detach/re-insert (`replaceWith` / `appendChild`) or visibility changes
            // always repaint the `<canvas>` even when `cols` & `rows` remain unchanged!
            pane.fitTerminal(false, { repaint: true });
          });
        });
        resizeObserver.observe(wrapEl);
      },
      dispose() {
        disposed = true;
        intentionalExit = true;
        connectSeq++;
        clearTimeout(readyTimer);
        clearTimeout(promoteReadyTimer);
        clearTimeout(reconnectTimer);
        clearTimeout(nativeCtrlVPasteFallbackTimer);
        if (paneLinkGuard.openTimer) clearTimeout(paneLinkGuard.openTimer);
        clearPaneClaudeSessionWatch(pane);
        if (pane.stateStabilizeTimer) clearTimeout(pane.stateStabilizeTimer);
        if (resizeRaf) cancelAnimationFrame(resizeRaf);
        clearPendingWriteQueue();
        closeCurrentSocket();
        try { resizeObserver?.disconnect(); } catch {}
        try { term?.dispose(); } catch {}
      }
    };

    section.addEventListener('pointerdown', () => {
      if (focusZone !== 'terminal' || focusedTermPaneId !== id) {
        setFocusZone('terminal', id, false);
      }
    });

    termPanes.set(id, pane);
    return pane;
  }

  // =========================================================================
  // GENERIC RECURSIVE TREE HELPERS FOR BOTH ZONES
  // =========================================================================
  function applyBranchSizes(branch) {
    const r = Math.min(0.86, Math.max(0.14, branch.ratio));
    branch.ratio = r;
    const pctA = (r * 100).toFixed(2);
    const pctB = ((1 - r) * 100).toFixed(2);
    branch.first.el.style.flex = `0 0 calc(${pctA}% - 2.5px)`;
    branch.second.el.style.flex = `0 0 calc(${pctB}% - 2.5px)`;
  }

  function replaceTreeNode(current, targetId, replacement) {
    if (!current) return replacement;
    if (current.type === 'pane') {
      return current.id === targetId ? replacement : current;
    }
    current.first = replaceTreeNode(current.first, targetId, replacement);
    current.second = replaceTreeNode(current.second, targetId, replacement);
    return current;
  }

  function findParentBranch(current, childNode) {
    if (!current || current.type === 'pane') return null;
    if (current.first === childNode || current.second === childNode) return current;
    return findParentBranch(current.first, childNode) || findParentBranch(current.second, childNode);
  }

  function firstLeafPane(node) {
    if (!node) return null;
    if (node.type === 'pane') return node;
    return firstLeafPane(node.first) || firstLeafPane(node.second);
  }

  function bindBranchResizerEvents(branch) {
    const { el: branchEl, resizerEl } = branch;
    resizerEl.addEventListener('pointerdown', (e) => {
      e.preventDefault();
      isDraggingSplit = true;
      try { resizerEl.setPointerCapture(e.pointerId); } catch {}
      resizerEl.classList.add('is-dragging');
      let dragRaf = 0;
      let finished = false;
      const onMove = (ev) => {
        const cx = ev.clientX;
        const cy = ev.clientY;
        if (dragRaf) return;
        dragRaf = requestAnimationFrame(() => {
          dragRaf = 0;
          const rect = branchEl.getBoundingClientRect();
          if (rect.width <= 0 || rect.height <= 0) return;
          branch.ratio =
            branch.direction === 'vertical'
              ? (cx - rect.left) / rect.width
              : (cy - rect.top) / rect.height;
          applyBranchSizes(branch);
          fitAllTerminals(false, { repaint: true, deferPtyResize: true });
        });
      };
      const onUp = () => {
        if (finished) return;
        finished = true;
        isDraggingSplit = false;
        if (dragRaf) cancelAnimationFrame(dragRaf);
        resizerEl.classList.remove('is-dragging');
        resizerEl.removeEventListener('pointermove', onMove);
        resizerEl.removeEventListener('pointerup', onUp);
        resizerEl.removeEventListener('pointercancel', onUp);
        resizerEl.removeEventListener('lostpointercapture', onUp);
        fitAllTerminals(false, { repaint: true });
        if (termZoneEl?.contains(branchEl)) {
          scheduleSaveWorkspaceState();
        }
      };
      resizerEl.addEventListener('pointermove', onMove);
      resizerEl.addEventListener('pointerup', onUp);
      resizerEl.addEventListener('pointercancel', onUp);
      resizerEl.addEventListener('lostpointercapture', onUp);
    });
    resizerEl.addEventListener('dblclick', () => {
      branch.ratio = 0.5;
      applyBranchSizes(branch);
      fitAllTerminals(false, { repaint: true });
      if (termZoneEl?.contains(branchEl)) {
        scheduleSaveWorkspaceState();
      }
      showToast('Split 50 / 50');
    });
  }

  function buildSplitBranch(firstNode, secondNode, direction, initialRatio = 0.5) {
    const dir = direction === 'horizontal' ? 'horizontal' : 'vertical';
    const branchEl = document.createElement('div');
    branchEl.className = 'mdv-split-branch';
    branchEl.setAttribute('data-direction', dir);

    const resizerEl = document.createElement('div');
    resizerEl.className = 'mdv-split-resizer';
    resizerEl.title = 'Arrastra para redimensionar · Doble clic 50/50';

    const branch = {
      type: 'split',
      id: `split-${nextNodeSeq++}`,
      direction: dir,
      ratio: typeof initialRatio === 'number' && Number.isFinite(initialRatio) ? initialRatio : 0.5,
      el: branchEl,
      resizerEl,
      first: firstNode,
      second: secondNode
    };

    branchEl.append(firstNode.el, resizerEl, secondNode.el);
    applyBranchSizes(branch);
    bindBranchResizerEvents(branch);
    return branch;
  }

  function createBranchAround(targetPane, newPane, direction) {
    const placeholder = document.createElement('span');
    targetPane.el.replaceWith(placeholder);
    const branch = buildSplitBranch(targetPane, newPane, direction, 0.5);
    placeholder.replaceWith(branch.el);
    return branch;
  }

  // Dirección automática de un split nuevo: junto al panel ("vertical") si es más ancho que alto,
  // debajo ("horizontal") si es más alto que ancho. Un panel oculto/sin medidas cae a "vertical".
  function autoSplitDirection(el) {
    const r = el?.getBoundingClientRect?.();
    if (!r || r.width < 10 || r.height < 10) return 'vertical';
    return r.width >= r.height ? 'vertical' : 'horizontal';
  }

  // v2.8: los paneles Markdown son hojas del mismo árbol de splits que las terminales.
  function placeMarkdownPane(newPane, targetPane, direction = null) {
    clearZoomedTerminalPane({ fit: false });
    newPane.el.style.flex = '1 1 100%';
    if (!termRootTree) {
      termRootTree = newPane;
      termZoneEl.appendChild(newPane.el);
      return;
    }
    const target = targetPane || activeTermPane() || firstLeafPane(termRootTree);
    if (!target) {
      termRootTree = newPane;
      termZoneEl.appendChild(newPane.el);
      return;
    }
    const dir = direction || autoSplitDirection(target.el);
    const branch = createBranchAround(target, newPane, dir);
    termRootTree = replaceTreeNode(termRootTree, target.id, branch);
  }

  // Abre un .md en un split NUEVO junto a una terminal (la dirección se elige según el espacio libre).
  // Nunca reemplaza el contenido de otro panel; si ese mismo archivo ya está abierto en la pestaña actual, enfoca ese panel.
  async function openMarkdownBeside(termPaneId, filePath, { direction = null, focus = true } = {}) {
    const refTerm = termPaneId ? termPanes.get(termPaneId) : null;
    if (refTerm && refTerm.tabId && refTerm.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(refTerm.tabId, { focus: false, announce: false });
    }
    const file = filePath || initCfg.currentFile || '';
    const sameFile = file
      ? visibleMdPanes().find(
          (mp) => mp.filePath && normalizeComparablePath(mp.filePath) === normalizeComparablePath(file)
        )
      : null;
    if (sameFile) {
      if (focus) setFocusZone('markdown', sameFile.id, false);
      showToast(`${mdBaseName(file)} ya está abierto`);
      return sameFile;
    }
    const target = refTerm && !isPaneEffectivelyHidden(refTerm) ? refTerm : activeTermPane();
    const pane = createMarkdownPane({
      filePath: file,
      relPath: file ? file.split(/[\\/]/).pop() : 'Markdown'
    });
    placeMarkdownPane(pane, target, direction);
    updateZoneCounts();
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    setTimeout(() => fitAllTerminals(false, { repaint: true }), 80);
    const loaded = await loadDocumentInPane(pane.id, file, { preserveScroll: false });
    if (loaded === false && !pane.filePath) {
      showToast(`No se pudo abrir ${file ? file.split(/[\\/]/).pop() : 'el documento'}`);
      closeMarkdownPane(pane.id);
      return null;
    }
    if (focus) setFocusZone('markdown', pane.id, false);
    scheduleSaveWorkspaceState();
    return pane;
  }

  // Duplica un panel Markdown en un split (o abre uno nuevo junto a la terminal si no hay ninguno).
  async function splitMarkdownPane(targetId, direction = 'vertical', filePath = null) {
    const targetPane = mdPanes.get(targetId) || activeMdPane();
    if (!targetPane) {
      return openMarkdownBeside(focusedTermPaneId, filePath || '', { direction });
    }
    const fileToOpen = filePath ?? targetPane.filePath ?? initCfg.currentFile ?? '';
    const newPane = createMarkdownPane({
      filePath: fileToOpen,
      relPath: fileToOpen ? fileToOpen.split(/[\\/]/).pop() : 'Markdown'
    });
    placeMarkdownPane(newPane, targetPane, direction);
    updateZoneCounts();
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));

    await loadDocumentInPane(newPane.id, fileToOpen, { preserveScroll: false });
    if (!filePath) {
      newPane.scroller.scrollTop = targetPane.scroller.scrollTop;
    }
    setFocusZone('markdown', newPane.id, false);
    scheduleSaveWorkspaceState();
    showToast(direction === 'vertical' ? 'MD Split Right' : 'MD Split Down');
    return newPane;
  }

  function detachPaneFromTreeInTab(tab, pane) {
    if (!tab || !pane) return null;
    const isAct = tab.id === activeWorkspaceTabId;
    let root = isAct ? termRootTree : tab.rootTree;
    if (!root) return null;
    if (root === pane) {
      root = null;
      pane.el.remove();
      if (isAct) termRootTree = null;
      tab.rootTree = null;
      return null;
    }
    const parentBranch = findParentBranch(root, pane);
    if (!parentBranch) return null;
    const sibling = parentBranch.first === pane ? parentBranch.second : parentBranch.first;
    sibling.el.style.flex = parentBranch.el.style.flex || '1 1 100%';
    parentBranch.el.replaceWith(sibling.el);

    const grandParent = findParentBranch(root, parentBranch);
    if (!grandParent) {
      root = sibling;
      sibling.el.style.flex = '1 1 100%';
    } else {
      if (grandParent.first === parentBranch) grandParent.first = sibling;
      else grandParent.second = sibling;
      applyBranchSizes(grandParent);
    }
    if (isAct) termRootTree = root;
    tab.rootTree = root;
    return sibling;
  }

  function detachPaneFromTermTree(pane) {
    if (!pane || pane.isHidden) return null;
    const targetTab =
      getWorkspaceTabById(pane.tabId || activeWorkspaceTabId) || getActiveWorkspaceTab();
    if (!targetTab) {
      if (termRootTree === pane) {
        termRootTree = null;
        pane.el.remove();
      }
      return null;
    }
    return detachPaneFromTreeInTab(targetTab, pane);
  }

  function attachPaneToTermTree(pane, preferredDirection = null) {
    if (!workspaceRestoring) {
      clearZoomedTerminalPane({ fit: false });
    }
    pane.el.style.flex = '1 1 100%';
    if (!termRootTree) {
      termRootTree = pane;
      termZoneEl.appendChild(pane.el);
      return;
    }
    const target = activeTermPane() || firstTermLeaf(termRootTree) || firstLeafPane(termRootTree);
    if (!target) {
      termRootTree = pane;
      termZoneEl.appendChild(pane.el);
      return;
    }
    const dir = preferredDirection || autoSplitDirection(target.el);
    const branch = createBranchAround(target, pane, dir);
    termRootTree = replaceTreeNode(termRootTree, target.id, branch);
  }

  function hideTerminalPane(paneId) {
    const pane = termPanes.get(paneId);
    if (!pane || pane.isHidden) return;
    if (zoomedTermPaneId === paneId) {
      zoomedTermPaneId = null;
    }
    const sibling = detachPaneFromTermTree(pane);
    pane.isHidden = true;
    pane.setOutputPaused?.(true);
    if (pane.term) pane.term.options.cursorBlink = false;
    pane.section.classList.remove('is-focused', 'is-zone-focused');
    pane.term?.blur?.();
    termParkEl?.appendChild(pane.el);

    if (focusedTermPaneId === paneId) {
      const next = firstTermLeaf(sibling) || firstTermLeaf(termRootTree);
      focusedTermPaneId = next ? next.id : null;
      if (focusZone === 'terminal' && next) {
        setFocusZone('terminal', next.id, false);
      }
    }
    refreshSetHomeButtons();
    updateZoneCounts();
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    if (pane.taskMeta?.id) {
      reconcilePrimaryTaskTerminal(pane.taskMeta.id);
    }
    syncTaskCardAfterTermChange(pane.taskMeta?.id);
    scheduleSaveWorkspaceState();
    showToast(pane.taskMeta ? `Oculta en 2° plano: ${pane.taskMeta.code}` : 'Terminal oculta en 2° plano');
  }

  function showTerminalPane(paneId) {
    const pane = termPanes.get(paneId);
    if (!pane) return;
    if (pane.tabId && pane.tabId !== activeWorkspaceTabId) {
      if (!getWorkspaceTabById(pane.tabId)) {
        pane.tabId = activeWorkspaceTabId;
      } else {
        switchWorkspaceTab(pane.tabId, { focus: false, announce: false });
      }
    }
    const wasHidden = pane.isHidden;
    if (pane.isHidden) {
      pane.isHidden = false;
      attachPaneToTermTree(pane);
    } else {
      clearZoomedTerminalPane({ fit: false });
    }
    if (pane.taskMeta?.id && !pane.worktreeMeta) {
      reconcilePrimaryTaskTerminal(pane.taskMeta.id, { preferredPaneId: pane.id });
    }
    if (!pane.term?.element) {
      pane.boot();
    }
    updateZoneCounts();
    setFocusZone('terminal', pane.id, false);
    if (wasHidden) {
      pane.setOutputPaused?.(false);
    }
    pane.ensureHealthyConnection?.({ afterWake: true, forceSync: false, repaint: false });
    requestAnimationFrame(() => {
      if (pane.isHidden) return;
      fitAllTerminals(false, { repaint: true });
      pane.fitTerminal(true, { repaint: true });
      setTimeout(() => {
        if (!pane.isHidden) {
          fitAllTerminals(false, { repaint: true });
        }
      }, 90);
    });
    syncTaskCardAfterTermChange(pane.taskMeta?.id);
    scheduleSaveWorkspaceState();
    showToast(pane.taskMeta ? `Terminal activa: ${pane.taskMeta.code}` : 'Terminal activa');
  }

  function mountAndBootTaskPane(newPane, initialCommand = '') {
    attachPaneToTermTree(newPane);
    updateZoneCounts();
    newPane.boot();
    if (initialCommand) {
      newPane.runShellCommand(initialCommand);
    }
    setFocusZone('terminal', newPane.id, false);
    requestAnimationFrame(() => {
      fitAllTerminals(false, { repaint: true });
      setTimeout(() => {
        if (!newPane.isHidden) {
          fitAllTerminals(false, { repaint: true });
        }
      }, 90);
    });
  }

  function extractCleanTaskCodeForPane(pane) {
    if (!pane?.taskMeta) return '';
    if (isNonClickUpItemKey(pane.taskMeta.id)) return '';
    const rawCode = String(pane.taskMeta.code || '').trim().replace(/^#/, '');
    if (/^[A-Za-z]{2,12}-\d+$/.test(rawCode)) return rawCode.toUpperCase();
    const m = String(pane.taskMeta.name || '').match(/\b([A-Za-z]{2,12}-\d+)\b/);
    if (m) return m[1].toUpperCase();
    return rawCode.toUpperCase();
  }

  function normalizeLocalPathCompareKey(raw) {
    return String(raw || '')
      .trim()
      .replace(/\\/g, '/')
      .replace(/\/+$/, '')
      .toLowerCase();
  }

  function renderPaneWorktreeButtons(pane, worktrees) {
    if (!pane?.wtSlotEl) return;
    const list = Array.isArray(worktrees) ? worktrees.slice(0, 6) : [];
    const prevKey = JSON.stringify(pane.worktrees || []);
    const nextKey = JSON.stringify(list);
    if (prevKey === nextKey) return;
    pane.worktrees = list;
    if (!list.length) {
      pane.wtSlotEl.innerHTML = '';
      pane.wtSlotEl.hidden = true;
      return;
    }
    const taskCode = extractCleanTaskCodeForPane(pane) || pane.taskMeta?.code || '';
    pane.wtSlotEl.innerHTML = list
      .map((wt) => {
        const exists = wt.exists !== false;
        const label = list.length === 1 ? `Worktree (${wt.repo})` : wt.repo;
        const cls = exists ? 'mdv-pane-btn mdv-wt-btn is-exists' : 'mdv-pane-btn mdv-wt-btn is-pending';
        const prefix = exists ? '⎇' : '+⎇';
        const tip = exists
          ? `Abrir terminal en worktree existente: ${wt.path}`
          : `Clonar en worktree (${wt.repo}) para ${taskCode} y abrir terminal`;
        return `<button type="button" class="${cls}" data-open-worktree="${escapeHtmlAttr(wt.path)}" data-wt-repo="${escapeHtmlAttr(wt.repo)}" data-wt-repo-path="${escapeHtmlAttr(wt.repoPath || '')}" data-wt-exists="${exists ? '1' : '0'}" data-source-pane="${pane.id}" title="${escapeHtmlAttr(tip)}">${prefix} ${escapeHtmlAttr(label)}</button>`;
      })
      .join('');
    pane.wtSlotEl.hidden = false;
    const paneWsl = (!pane.instabox && pane.wslDistro) || resolveCurrentWslDistro() || '';
    for (const wt of list) {
      if (wt && wt.exists !== false && wt.path) {
        requestPtyPrewarm({ cwd: wt.path, wslDistro: paneWsl });
        break;
      }
    }
  }

  let wtCheckInFlight = false;
  async function refreshTaskTerminalWorktrees({ force = false } = {}) {
    if (wtCheckInFlight && !force) return;
    const panesByCode = new Map();
    let sampleCwd = '';
    for (const p of termPanes.values()) {
      if (p.taskMeta && !p.worktreeMeta) {
        const code = extractCleanTaskCodeForPane(p);
        if (code) {
          if (!panesByCode.has(code)) panesByCode.set(code, []);
          panesByCode.get(code).push(p);
        }
        if (!sampleCwd) {
          const cand = (!parseInstaboxUri(p.liveCwd) && p.liveCwd) || p.cwd || '';
          if (cand && !parseInstaboxUri(cand)) sampleCwd = cand;
        }
      }
    }
    if (!panesByCode.size) return;

    wtCheckInFlight = true;
    try {
      const qp = new URLSearchParams({
        codes: Array.from(panesByCode.keys()).join(',')
      });
      if (sampleCwd) qp.set('cwd', sampleCwd);
      if (force) qp.set('refresh', '1');
      const res = await fetch(`/api/task-worktrees?${qp.toString()}`, {
        cache: 'no-store'
      });
      if (!res.ok) return;
      const data = await res.json();
      const byCode = data?.worktreesByCode || {};
      for (const [code, panes] of panesByCode.entries()) {
        const wts = byCode[code] || [];
        for (const p of panes) {
          renderPaneWorktreeButtons(p, wts);
        }
      }
    } catch {
    } finally {
      wtCheckInFlight = false;
    }
  }

  setInterval(() => {
    if (document.visibilityState !== 'hidden') {
      refreshTaskTerminalWorktrees();
    }
  }, 5000);

  function findExistingWorktreePane(taskId, wtPath, wtRepo) {
    const wantKey = normalizeLocalPathCompareKey(wtPath);
    const repoLow = String(wtRepo || '').toLowerCase();
    for (const p of termPanes.values()) {
      if (!p.worktreeMeta) continue;
      if (wantKey && normalizeLocalPathCompareKey(p.worktreeMeta.path) === wantKey) {
        return p;
      }
      if (
        taskId &&
        p.worktreeMeta.taskId === taskId &&
        repoLow &&
        String(p.worktreeMeta.repo || '').toLowerCase() === repoLow
      ) {
        return p;
      }
    }
    return null;
  }

  function openTaskWorktreeTerminal(sourcePaneId, wtPath, wtRepo, { created = false } = {}) {
    if (!wtPath) return;
    const sourcePane = sourcePaneId ? termPanes.get(sourcePaneId) : null;
    const taskId = sourcePane?.taskMeta?.id || '';
    const existingWtPane = findExistingWorktreePane(taskId, wtPath, wtRepo);
    if (existingWtPane) {
      if (existingWtPane.tabId && existingWtPane.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(existingWtPane.tabId, { focus: false, announce: false });
      }
      if (existingWtPane.isHidden) {
        showTerminalPane(existingWtPane.id);
      } else {
        clearZoomedTerminalPane({ fit: false });
        setFocusZone('terminal', existingWtPane.id, false);
        requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
      }
      showToast(created ? `Worktree creado: ${wtRepo || wtPath}` : `Worktree activo: ${wtRepo || wtPath}`);
      return;
    }

    clearZoomedTerminalPane({ fit: false });
    const targetPane =
      (sourcePane && !sourcePane.isHidden ? sourcePane : null) || activeTermPane();
    const taskCode = sourcePane ? extractCleanTaskCodeForPane(sourcePane) : '';
    const inheritWsl =
      (!sourcePane?.instabox && sourcePane?.wslDistro) || resolveCurrentWslDistro() || '';
    const newPane = createTerminalPane({
      cwd: wtPath,
      explicitCwd: true,
      wslDistro: inheritWsl,
      taskMeta: sourcePane?.taskMeta ? { ...sourcePane.taskMeta } : null,
      worktreeMeta: {
        taskId,
        code: taskCode,
        repo: wtRepo || wtPath.split(/[/\\]/).filter(Boolean).pop() || 'worktree',
        path: wtPath
      }
    });

    if (!targetPane) {
      termRootTree = newPane;
      termZoneEl.appendChild(newPane.el);
    } else {
      const rect = targetPane.el.getBoundingClientRect();
      const dir = rect.width >= 900 ? 'vertical' : 'horizontal';
      const branch = createBranchAround(targetPane, newPane, dir);
      termRootTree = replaceTreeNode(termRootTree, targetPane.id, branch);
    }

    updateZoneCounts();
    newPane.boot();
    setFocusZone('terminal', newPane.id, false);
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    scheduleSaveWorkspaceState();
    showToast(created ? `Worktree creado: ${wtRepo || wtPath}` : `Worktree: ${wtRepo || wtPath}`);
  }

  async function handleTaskWorktreeButtonClick(btnEl) {
    if (!btnEl || btnEl.disabled) return;
    const srcPaneId = btnEl.getAttribute('data-source-pane') || '';
    const wtRepo = btnEl.getAttribute('data-wt-repo') || '';
    const wtRepoPath = btnEl.getAttribute('data-wt-repo-path') || '';
    const wtPath = btnEl.getAttribute('data-open-worktree') || '';
    const alreadyExistsHint = btnEl.getAttribute('data-wt-exists') === '1';
    const srcPane = srcPaneId ? termPanes.get(srcPaneId) : null;
    const code = srcPane ? extractCleanTaskCodeForPane(srcPane) : '';

    if (!code || !wtRepo) {
      if (wtPath) openTaskWorktreeTerminal(srcPaneId, wtPath, wtRepo);
      return;
    }

    // Fast path: if worktree already exists on disk, open or focus its terminal immediately without blocking on `/api/task-worktrees/ensure`!
    if (alreadyExistsHint && wtPath) {
      openTaskWorktreeTerminal(srcPaneId, wtPath, wtRepo, { created: false });
      return;
    }

    btnEl.disabled = true;
    btnEl.classList.add('is-loading');
    try {
      const paneCwd =
        (srcPane && !parseInstaboxUri(srcPane.liveCwd) && srcPane.liveCwd) ||
        srcPane?.cwd ||
        '';
      const res = await fetch('/api/task-worktrees/ensure', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          code,
          repo: wtRepo,
          repoPath: wtRepoPath || undefined,
          cwd: paneCwd || undefined,
          wslDistro: (!srcPane?.instabox && srcPane?.wslDistro) || resolveCurrentWslDistro() || undefined
        })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data?.ok || !data?.path) {
        showToast(data?.error || `No se pudo preparar el worktree (${wtRepo})`);
        return;
      }
      refreshTaskTerminalWorktrees({ force: true });
      openTaskWorktreeTerminal(srcPaneId, data.path, data.repo || wtRepo, {
        created: Boolean(data.created)
      });
    } catch {
      showToast(`Error de red al preparar worktree (${wtRepo})`);
    } finally {
      if (btnEl.isConnected) {
        btnEl.disabled = false;
        btnEl.classList.remove('is-loading');
      }
    }
  }

  function resolveTaskCloseCode(task) {
    if (task?.customId) return String(task.customId).trim();
    const m = String(task?.name || '').match(/\b([A-Za-z]{2,10}-\d+)\b/);
    if (m) return m[1];
    return String(task?.id || '').trim();
  }

  let wtDeferredTimer = 0;
  function scheduleRefreshTaskWorktrees(delayMs = 80, { force = false } = {}) {
    clearTimeout(wtDeferredTimer);
    wtDeferredTimer = setTimeout(() => {
      wtDeferredTimer = 0;
      refreshTaskTerminalWorktrees({ force });
    }, delayMs);
  }

  function resolveTaskTerminalSpawnSpec() {
    const active = activeTermPane();
    const wslDistro =
      (!active?.instabox && active?.wslDistro) || resolveCurrentWslDistro() || '';
    let cwd = resolvePreferredCwd();
    if (wslDistro) {
      const uncM = String(cwd || '')
        .replace(/\//g, '\\')
        .match(/^\\\\wsl(?:\.localhost|\$)\\([^\\]+)(?:\\|$)/i);
      if (uncM && uncM[1].toLowerCase() !== wslDistro.toLowerCase()) {
        const activeLocal =
          active && !active.instabox && !parseInstaboxUri(active.liveCwd) ? active.liveCwd : '';
        const activeUnc = String(activeLocal || '')
          .replace(/\//g, '\\')
          .match(/^\\\\wsl(?:\.localhost|\$)\\([^\\]+)(?:\\|$)/i);
        cwd =
          activeLocal && (!activeUnc || activeUnc[1].toLowerCase() === wslDistro.toLowerCase())
            ? activeLocal
            : initCfg.localLaunchDir || '';
      }
    }
    return { cwd, wslDistro };
  }

  function launchClaudeCloseTask(task) {
    if (!task?.id) return;
    const closeCode = resolveTaskCloseCode(task);
    if (!closeCode) return;
    const safeCode = closeCode.replace(/(["\\$`])/g, '\\$1');
    const claudeCmd = `claude "/close-task ${safeCode}"`;

    const existingPane = findExistingPaneForTask(task);

    if (!existingPane) {
      const code = task.customId || `#${task.id}`;
      const spec = resolveTaskTerminalSpawnSpec();
      const pristinePane = findPristineIdleDefaultPane(spec.wslDistro);
      if (pristinePane) {
        associateExistingPaneWithTask(pristinePane, task);
        setFocusZone('terminal', pristinePane.id, false);
        pristinePane.runShellCommand(claudeCmd);
        scheduleRefreshTaskWorktrees(250);
        showToast(`Claude: /close-task ${closeCode}`);
        return;
      }
      const newPane = createTerminalPane({
        cwd: spec.cwd,
        wslDistro: spec.wslDistro,
        taskMeta: {
          id: task.id,
          code,
          name: task.name || code,
          url: task.url || '',
          status: task.status || '',
          statusColor: task.statusColor || ''
        }
      });
      taskTerminals.set(task.id, newPane.id);
      cuState.pinnedTasks.set(task.id, task);
      mountAndBootTaskPane(newPane, claudeCmd);
      syncTaskCardAfterTermChange(task.id);
      scheduleSaveWorkspaceState();
      scheduleRefreshTaskWorktrees(250);
      showToast(`Claude: /close-task ${closeCode}`);
      return;
    }

    if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
    }
    if (existingPane.isHidden) {
      showTerminalPane(existingPane.id);
    } else {
      clearZoomedTerminalPane({ fit: false });
      existingPane.ensureHealthyConnection?.({ afterWake: false });
      setFocusZone('terminal', existingPane.id, false);
      requestAnimationFrame(() => {
        fitAllTerminals(false, { repaint: true });
      });
    }
    existingPane.runShellCommand(claudeCmd);
    showToast(`Claude: /close-task ${closeCode}`);
  }

  async function toggleTaskTerminal(task) {
    if (!task?.id) return;
    const existingPane = findExistingPaneForTask(task);

    if (!existingPane) {
      const code = task.customId || `#${task.id}`;
      const spec = resolveTaskTerminalSpawnSpec();
      const pristinePane = findPristineIdleDefaultPane(spec.wslDistro);
      let targetPane = pristinePane;
      if (pristinePane) {
        associateExistingPaneWithTask(pristinePane, task);
        setFocusZone('terminal', pristinePane.id, false);
        scheduleRefreshTaskWorktrees(25, { force: true });
      } else {
        targetPane = createTerminalPane({
          cwd: spec.cwd,
          wslDistro: spec.wslDistro,
          taskMeta: {
            id: task.id,
            code,
            name: task.name || code,
            url: task.url || '',
            status: task.status || '',
            statusColor: task.statusColor || ''
          }
        });
        taskTerminals.set(task.id, targetPane.id);
        cuState.pinnedTasks.set(task.id, task);
        mountAndBootTaskPane(targetPane, '');
        syncTaskCardAfterTermChange(task.id);
        scheduleSaveWorkspaceState();
        scheduleRefreshTaskWorktrees(25, { force: true });
      }
      targetPane._preparingContext = true;
      showToast(`Claude · Tarea ${code}`);

      try {
        const prepRes = await fetch('/api/clickup/prepare-context', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            task,
            wslDistro: targetPane.wslDistro || '',
            isInstabox: Boolean(targetPane.instabox)
          })
        });
        const prepData = await prepRes.json().catch(() => ({}));
        if (prepRes.ok && prepData?.shellCommand) {
          targetPane.runShellCommand(prepData.shellCommand);
        } else {
          targetPane.runShellCommand('claude');
        }
      } catch {
        targetPane.runShellCommand('claude');
      } finally {
        targetPane._preparingContext = false;
      }
      return;
    }

    if (existingPane._preparingContext) {
      if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      }
      setFocusZone('terminal', existingPane.id, false);
      return;
    }

    if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      if (existingPane.isHidden) {
        showTerminalPane(existingPane.id);
      } else {
        clearZoomedTerminalPane({ fit: false });
        existingPane.ensureHealthyConnection?.({ afterWake: false });
        setFocusZone('terminal', existingPane.id, false);
        requestAnimationFrame(() => {
          fitAllTerminals(false, { repaint: true });
        });
        showToast(`Terminal activa: ${existingPane.taskMeta?.code || task.customId || task.id}`);
      }
      return;
    }

    if (existingPane.isHidden) {
      showTerminalPane(existingPane.id);
    } else if (zoomedTermPaneId && zoomedTermPaneId !== existingPane.id) {
      // If another terminal was maximized over this task's pane, reveal & focus it instead of hiding!
      clearZoomedTerminalPane({ fit: false });
      existingPane.ensureHealthyConnection?.({ afterWake: false });
      setFocusZone('terminal', existingPane.id, false);
      requestAnimationFrame(() => {
        fitAllTerminals(false, { repaint: true });
      });
      showToast(`Terminal activa: ${existingPane.taskMeta?.code || task.customId || task.id}`);
    } else {
      hideTerminalPane(existingPane.id);
    }
  }

  // Split inside Principal Terminal Zone (Left)
  function splitTerminalPane(targetId, direction = 'vertical', cwd = '', extra = {}) {
    clearZoomedTerminalPane({ fit: false });
    const requested = targetId ? termPanes.get(targetId) : null;
    const targetPane = (requested && !requested.isHidden ? requested : null) || activeTermPane();
    const explicitBox = extra.instabox || null;
    const explicitRemote = extra.remoteCwd || '';
    const explicitWsl = extra.wslDistro || '';

    if (!targetPane) {
      const tp = createTerminalPane({
        cwd: cwd || resolvePreferredCwd(),
        explicitCwd: Boolean(cwd),
        wslDistro: explicitWsl || resolveCurrentWslDistro(),
        instabox: explicitBox,
        remoteCwd: explicitRemote
      });
      termRootTree = tp;
      termZoneEl.appendChild(tp.el);
      if (termEmptyEl) termEmptyEl.hidden = true;
      focusedTermPaneId = tp.id;
      updateZoneCounts();
      tp.boot();
      setFocusZone('terminal', tp.id, false);
      requestAnimationFrame(() => {
        fitAllTerminals(false, { repaint: true });
        tp.fitTerminal(true);
      });
      scheduleSaveWorkspaceState();
      return tp;
    }

    const inheritBox = explicitWsl ? null : explicitBox || targetPane.instabox || null;
    const inheritRemote = explicitBox
      ? explicitRemote || '~'
      : inheritBox
        ? targetPane.remoteCwd || '~'
        : '';
    const inheritWsl = inheritBox
      ? ''
      : explicitWsl || targetPane.wslDistro || resolveCurrentWslDistro();
    let inheritLocalCwd =
      !inheritBox && (cwd || (!parseInstaboxUri(targetPane.liveCwd) ? targetPane.liveCwd : ''))
        ? cwd || targetPane.liveCwd
        : resolvePreferredCwd();
    if (inheritWsl) {
      const uncM = String(inheritLocalCwd || '')
        .replace(/\//g, '\\')
        .match(/^\\\\wsl(?:\.localhost|\$)\\([^\\]+)(?:\\|$)/i);
      if (uncM && uncM[1].toLowerCase() !== inheritWsl.toLowerCase()) {
        inheritLocalCwd = initCfg.localLaunchDir || '';
      }
    }

    const newPane = createTerminalPane({
      cwd: inheritLocalCwd,
      explicitCwd: Boolean(cwd || (!inheritBox && inheritLocalCwd)),
      wslDistro: inheritWsl,
      instabox: inheritBox,
      remoteCwd: inheritRemote
    });
    const splitDir = direction || autoSplitDirection(targetPane.el);
    const branch = createBranchAround(targetPane, newPane, splitDir);
    termRootTree = replaceTreeNode(termRootTree, targetPane.id, branch);
    updateZoneCounts();
    newPane.boot();
    setFocusZone('terminal', newPane.id, false);
    requestAnimationFrame(() => {
      fitAllTerminals(false, { repaint: true });
      newPane.fitTerminal(true);
    });
    scheduleSaveWorkspaceState();
    showToast(
      inheritBox
        ? `Terminal Instabox (${inheritBox})`
        : explicitWsl
          ? `Terminal WSL (${explicitWsl})`
          : splitDir === 'vertical'
            ? 'Terminal Split Right'
            : 'Terminal Split Down'
    );
    return newPane;
  }

  // ---- Mover paneles (menú ⋯ y Alt+Shift+HJKL / ⌘⌥⇧+Flechas): mueve en la dirección pedida y ajusta el layout ----
  const MOVE_DIRS = [
    ['left', 'Izquierda', '←'],
    ['up', 'Arriba', '↑'],
    ['down', 'Abajo', '↓'],
    ['right', 'Derecha', '→']
  ];

  function treePaneById(id) {
    return termPanes.get(id) || mdPanes.get(id) || null;
  }

  // ¿El panel ya ocupa por completo ese borde de la zona (columna completa a izq/der, fila completa
  // arriba/abajo)? Entonces no hay nada más hacia donde moverlo en esa dirección.
  function isPaneDockedAtEdge(pane, dir) {
    if (!termZoneEl) return false;
    const r = pane.el.getBoundingClientRect();
    const z = termZoneEl.getBoundingClientRect();
    const tol = 6;
    const fullW = r.width >= z.width - tol * 2;
    const fullH = r.height >= z.height - tol * 2;
    if (dir === 'left') return r.left - z.left <= tol && fullH;
    if (dir === 'right') return z.right - r.right <= tol && fullH;
    if (dir === 'up') return r.top - z.top <= tol && fullW;
    return z.bottom - r.bottom <= tol && fullW;
  }

  // 'fit'  -> hay un panel vecino en esa dirección: se desprende de su sitio actual y se integra/ajusta hacia allá
  // 'edge' -> no hay vecino: el panel pasa a ocupar todo ese borde de la zona (fila o columna completa)
  // null   -> único panel visible o ya ocupa todo ese borde
  function paneMoveMode(pane, dir) {
    if (treePaneMap().size <= 1) return null;
    if (findNeighborInMap(pane, treePaneMap(), dir)) return 'fit';
    return isPaneDockedAtEdge(pane, dir) ? null : 'edge';
  }

  function countSameAxisSpan(node, axisDir) {
    if (!node || node.type !== 'split' || node.direction !== axisDir) return 1;
    return countSameAxisSpan(node.first, axisDir) + countSameAxisSpan(node.second, axisDir);
  }

  function rebalanceContiguousAxis(node, axisDir) {
    if (!node || node.type !== 'split' || node.direction !== axisDir) return;
    const w1 = countSameAxisSpan(node.first, axisDir);
    const w2 = countSameAxisSpan(node.second, axisDir);
    const total = w1 + w2;
    if (total > 0) {
      node.ratio = Math.max(0.15, Math.min(0.85, w1 / total));
      applyBranchSizes(node);
    }
    rebalanceContiguousAxis(node.first, axisDir);
    rebalanceContiguousAxis(node.second, axisDir);
  }

  function findAxisChainRoot(root, targetNode, axisDir) {
    let cur = targetNode;
    while (cur) {
      const par = findParentBranch(root, cur);
      if (par && par.direction === axisDir) {
        cur = par;
      } else {
        break;
      }
    }
    return cur;
  }

  function rebalanceAroundNode(node) {
    if (!termRootTree || !node) return;
    if (node.type === 'split') {
      const chainRoot = findAxisChainRoot(termRootTree, node, node.direction);
      rebalanceContiguousAxis(chainRoot, node.direction);
      return;
    }
    const par = findParentBranch(termRootTree, node);
    if (par) {
      const chainRoot = findAxisChainRoot(termRootTree, par, par.direction);
      rebalanceContiguousAxis(chainRoot, par.direction);
    }
  }

  function insertPaneAroundTarget(targetPane, movingPane, splitDir, paneFirst) {
    movingPane.el.style.flex = '1 1 100%';
    const placeholder = document.createElement('span');
    targetPane.el.replaceWith(placeholder);
    const firstNode = paneFirst ? movingPane : targetPane;
    const secondNode = paneFirst ? targetPane : movingPane;
    const branch = buildSplitBranch(firstNode, secondNode, splitDir, 0.5);
    placeholder.replaceWith(branch.el);
    termRootTree = replaceTreeNode(termRootTree, targetPane.id, branch);
    const tab = getActiveWorkspaceTab();
    if (tab) tab.rootTree = termRootTree;
    rebalanceAroundNode(branch);
  }

  function movePaneIntoNeighborDirection(pane, neighbor, dir, srcRect) {
    const surviving = detachPaneFromTermTree(pane);
    if (surviving) {
      rebalanceAroundNode(surviving);
    }
    if (!termRootTree) {
      termRootTree = pane;
      termZoneEl.appendChild(pane.el);
      pane.el.style.flex = '1 1 100%';
      const tab = getActiveWorkspaceTab();
      if (tab) tab.rootTree = termRootTree;
      return;
    }

    // Caso 2 paneles totales: al desprender `pane`, `neighbor` queda como única raíz -> colocar `pane` en el lado `dir`.
    if (termRootTree === neighbor) {
      const splitDir = dir === 'left' || dir === 'right' ? 'vertical' : 'horizontal';
      const paneFirst = dir === 'left' || dir === 'up';
      insertPaneAroundTarget(neighbor, pane, splitDir, paneFirst);
      return;
    }

    // Caso 3+ paneles: medir la nueva geometría de `neighbor` tras liberar el hueco anterior y ajustar la división
    // para aprovechar la dimensión más amplia sin intercambiar posiciones con `neighbor`.
    const nRect = neighbor.el.getBoundingClientRect();
    const srcCx = (srcRect.left + srcRect.right) / 2;
    const srcCy = (srcRect.top + srcRect.bottom) / 2;
    const nCx = (nRect.left + nRect.right) / 2;
    const nCy = (nRect.top + nRect.bottom) / 2;

    let splitDir;
    let paneFirst;

    if (dir === 'left' || dir === 'right') {
      // Si el vecino ahora es mucho más ancho que alto (p.ej. fila ancha), cabe lado a lado;
      // si es columna vertical o cuadrada, apilar arriba/abajo dentro de esa columna.
      if (nRect.width >= nRect.height * 1.25) {
        splitDir = 'vertical';
        paneFirst = dir === 'left';
      } else {
        splitDir = 'horizontal';
        paneFirst = Math.abs(srcCy - nCy) > 16 ? srcCy < nCy : false;
      }
    } else {
      // Movimiento arriba/abajo: si el vecino es fila ancha, acomodar lado a lado respetando izq/der;
      // si es columna alta, apilar en la dirección solicitada.
      if (nRect.width >= nRect.height * 1.15) {
        splitDir = 'vertical';
        paneFirst = Math.abs(srcCx - nCx) > 16 ? srcCx < nCx : false;
      } else {
        splitDir = 'horizontal';
        paneFirst = dir === 'up';
      }
    }

    insertPaneAroundTarget(neighbor, pane, splitDir, paneFirst);
  }

  function movePaneToZoneEdge(pane, dir) {
    const surviving = detachPaneFromTermTree(pane);
    if (surviving) {
      rebalanceAroundNode(surviving);
    }
    const root = termRootTree;
    if (!root) {
      termRootTree = pane;
      termZoneEl.appendChild(pane.el);
      pane.el.style.flex = '1 1 100%';
      const tab = getActiveWorkspaceTab();
      if (tab) tab.rootTree = termRootTree;
      return;
    }
    pane.el.style.flex = '1 1 100%';
    const direction = dir === 'left' || dir === 'right' ? 'vertical' : 'horizontal';
    const paneFirst = dir === 'left' || dir === 'up';
    const holder = document.createElement('span');
    root.el.replaceWith(holder);
    const branch = buildSplitBranch(
      paneFirst ? pane : root,
      paneFirst ? root : pane,
      direction,
      0.5
    );
    holder.replaceWith(branch.el);
    branch.el.style.flex = '1 1 100%';
    termRootTree = branch;
    const tab = getActiveWorkspaceTab();
    if (tab) tab.rootTree = termRootTree;
    rebalanceContiguousAxis(branch, direction);
  }

  function movePaneInTree(paneId, dir) {
    const pane = treePaneById(paneId);
    if (!pane || pane.isHidden) return;
    if (zoomedTermPaneId) {
      showToast('Restaura la vista (Ctrl+Shift+X) para mover paneles');
      return;
    }
    const mode = paneMoveMode(pane, dir);
    if (!mode) return;
    const srcRect = pane.el.getBoundingClientRect();
    const neighbor = mode === 'fit' ? findNeighborInMap(pane, treePaneMap(), dir) : null;
    const scrollTop = pane.kind === 'markdown' ? pane.scroller.scrollTop : 0;
    if (neighbor) {
      movePaneIntoNeighborDirection(pane, neighbor, dir, srcRect);
    } else {
      movePaneToZoneEdge(pane, dir);
    }
    requestAnimationFrame(() => {
      fitAllTerminals(false, { repaint: true });
      if (pane.kind === 'markdown') pane.scroller.scrollTop = scrollTop;
    });
    setTimeout(() => fitAllTerminals(false, { repaint: true }), 90);
    setFocusZone(pane.kind === 'markdown' ? 'markdown' : 'terminal', pane.id, false);
    scheduleSaveWorkspaceState();
    showToast(mode === 'fit' ? 'Panel movido y ajustado' : 'Panel acoplado al borde');
  }

  // Atajo de teclado: mueve el panel con foco (terminal o markdown) en esa dirección.
  function moveFocusedPane(dir) {
    const id = focusZone === 'markdown' ? focusedMdPaneId : focusedTermPaneId;
    if (id) movePaneInTree(id, dir);
  }

  function closeMovePopover() {
    document.querySelectorAll('.mdv-move-pop').forEach((el) => el.remove());
    // El botón que lo abrió deja de estar "expandido" (si no, el siguiente clic lo trata como cierre)
    document
      .querySelectorAll('[data-pane-move-menu][aria-expanded="true"]')
      .forEach((b) => b.setAttribute('aria-expanded', 'false'));
  }

  function openMoveMenu(btn, paneId) {
    const wasOpen = btn.getAttribute('aria-expanded') === 'true';
    closeMovePopover();
    if (wasOpen) return;
    const pane = treePaneById(paneId);
    if (!pane) return;
    if (zoomedTermPaneId) {
      showToast('Restaura la vista (Ctrl+Shift+X) para mover paneles');
      return;
    }
    const pop = document.createElement('div');
    pop.className = 'mdv-move-pop';
    pop.setAttribute('role', 'menu');
    for (const [dir, label, arrow] of MOVE_DIRS) {
      const mode = paneMoveMode(pane, dir);
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'mdv-move-item';
      b.setAttribute('role', 'menuitem');
      b.setAttribute('data-move-dir', dir);
      b.setAttribute('data-move-pane', paneId);
      b.disabled = !mode;
      b.title = !mode
        ? 'Ya ocupa ese borde'
        : mode === 'fit'
          ? 'Mover y ajustar hacia esa dirección'
          : 'Acoplar al borde de la zona';
      b.innerHTML = `<span class="mdv-move-arrow">${arrow}</span><span>${label}</span>`;
      pop.appendChild(b);
    }
    document.body.appendChild(pop);
    const r = btn.getBoundingClientRect();
    const pw = pop.offsetWidth || 150;
    pop.style.top = `${Math.round(r.bottom + 4)}px`;
    pop.style.left = `${Math.max(8, Math.round(Math.min(r.right - pw, window.innerWidth - pw - 8)))}px`;
    btn.setAttribute('aria-expanded', 'true');
  }

  document.addEventListener('keydown', (e) => {
    if (e.key === 'Escape' && document.querySelector('.mdv-move-pop')) {
      closeMovePopover();
      document.querySelectorAll('[data-pane-move-menu][aria-expanded="true"]').forEach((b) => b.setAttribute('aria-expanded', 'false'));
    }
  }, true);

  function closeMarkdownTocPopovers() {
    document.querySelectorAll('.mdv-md-toc-pop').forEach((el) => el.remove());
  }

  function toggleMarkdownTocPopover(paneId) {
    const mp = mdPanes.get(paneId);
    if (!mp) return;
    const existing = mp.section.querySelector('.mdv-md-toc-pop');
    closeMarkdownTocPopovers();
    if (existing) return;
    const items = mp.toc || [];
    const pop = document.createElement('div');
    pop.className = 'mdv-md-toc-pop';
    if (!items.length) {
      const empty = document.createElement('div');
      empty.className = 'mdv-md-toc-empty';
      empty.textContent = 'Sin encabezados';
      pop.appendChild(empty);
    }
    const decoder = document.createElement('div');
    for (const it of items) {
      decoder.innerHTML = String(it.text || '');
      const b = document.createElement('button');
      b.type = 'button';
      b.className = `mdv-md-toc-item mdv-toc-level-${Number(it.level) || 1}`;
      b.setAttribute('data-md-toc-item', String(it.id || ''));
      b.textContent = decoder.textContent || '';
      pop.appendChild(b);
    }
    mp.section.appendChild(pop);
  }

  // =========================================================================
  // WORKSPACE TABS CONTROLLER (#mdv-term-tabbar)
  // =========================================================================
  let activeTabRenameCleanup = null;

  function commitWorkspaceTabRename({ cancel = false } = {}) {
    if (typeof activeTabRenameCleanup === 'function') {
      activeTabRenameCleanup(cancel);
    }
  }

  function startWorkspaceTabRename(tabId) {
    const tab = getWorkspaceTabById(tabId);
    if (!tab || !termTabsEl) return;
    commitWorkspaceTabRename({ cancel: false });

    const titleSpan = termTabsEl.querySelector(`[data-ws-tab-title="${CSS.escape(tab.id)}"]`);
    if (!titleSpan) return;

    editingWorkspaceTabId = tab.id;
    const idx = workspaceTabs.indexOf(tab);
    const initialVal = tab.customTitle && tab.title ? tab.title : deriveWorkspaceTabDisplayTitle(tab, idx);
    const inp = document.createElement('input');
    inp.type = 'text';
    inp.className = 'mdv-term-tab-input';
    inp.value = initialVal;
    inp.placeholder = `Pestaña ${idx + 1}`;
    inp.spellcheck = false;
    inp.autocomplete = 'off';
    titleSpan.replaceWith(inp);

    let done = false;
    const finish = (cancelled = false) => {
      if (done) return;
      done = true;
      activeTabRenameCleanup = null;
      editingWorkspaceTabId = '';
      if (!cancelled) {
        const nextTitle = inp.value.trim();
        if (nextTitle) {
          tab.title = nextTitle;
          tab.customTitle = true;
        } else {
          tab.title = '';
          tab.customTitle = false;
        }
        scheduleSaveWorkspaceState();
      }
      renderWorkspaceTabBar();
      if (focusZone === 'terminal') {
        requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
      }
    };

    activeTabRenameCleanup = finish;

    inp.addEventListener('keydown', (ev) => {
      ev.stopPropagation();
      if (ev.key === 'Enter') {
        ev.preventDefault();
        finish(false);
      } else if (ev.key === 'Escape') {
        ev.preventDefault();
        finish(true);
      }
    });
    inp.addEventListener('blur', () => finish(false));
    inp.addEventListener('mousedown', (ev) => ev.stopPropagation());
    inp.addEventListener('click', (ev) => ev.stopPropagation());
    inp.focus();
    inp.select();
  }

  function switchWorkspaceTab(targetTabId, { focus = true, announce = false } = {}) {
    const nextTab = getWorkspaceTabById(targetTabId);
    if (!nextTab) return false;
    commitWorkspaceTabRename({ cancel: false });

    if (nextTab.id === activeWorkspaceTabId) {
      if (focus) {
        if (focusedTermPaneId) setFocusZone('terminal', focusedTermPaneId, false);
        else if (focusedMdPaneId) setFocusZone('markdown', focusedMdPaneId, false);
      }
      return true;
    }

    closeMovePopover();
    closeMarkdownTocPopovers();

    const prevTab = syncActiveTabRecordFromGlobals();
    const prevVisiblePanes = [];
    if (prevTab) {
      for (const tp of termPanes.values()) {
        if ((tp.tabId || prevTab.id) === prevTab.id && !tp.isHidden) {
          prevVisiblePanes.push(tp);
          const buf = tp.term?.buffer?.active;
          if (buf) {
            tp._parkedScrollState = {
              atBottom: buf.ydisp >= buf.ybase,
              ydisp: buf.ydisp
            };
          }
          if (tp.term) tp.term.options.cursorBlink = false;
          tp.term?.blur?.();
        }
      }
      if (prevTab.rootTree?.el && termParkEl) {
        termParkEl.appendChild(prevTab.rootTree.el);
      }
    }

    activeWorkspaceTabId = nextTab.id;
    termRootTree = nextTab.rootTree || null;

    // Pause previous tab's panes AFTER `activeWorkspaceTabId` switched & DOM moved to `termParkEl`
    // so `isPaneEffectivelyHidden(tp)` is `true`!
    for (const tp of prevVisiblePanes) {
      tp.setOutputPaused?.(true);
    }

    const validFocusedTerm =
      nextTab.focusedTermPaneId &&
      termPanes.get(nextTab.focusedTermPaneId)?.tabId === nextTab.id &&
      !termPanes.get(nextTab.focusedTermPaneId)?.isHidden
        ? nextTab.focusedTermPaneId
        : firstTermLeaf(termRootTree)?.id || null;
    focusedTermPaneId = validFocusedTerm;

    const validFocusedMd =
      nextTab.focusedMdPaneId && mdPanes.get(nextTab.focusedMdPaneId)?.tabId === nextTab.id
        ? nextTab.focusedMdPaneId
        : visibleMdPanes()[0]?.id || null;
    focusedMdPaneId = validFocusedMd;

    const validZoomed =
      nextTab.zoomedTermPaneId &&
      termPanes.get(nextTab.zoomedTermPaneId)?.tabId === nextTab.id &&
      !termPanes.get(nextTab.zoomedTermPaneId)?.isHidden
        ? nextTab.zoomedTermPaneId
        : null;
    zoomedTermPaneId = validZoomed;

    if (termRootTree?.el && termZoneEl) {
      termRootTree.el.style.flex = '1 1 100%';
      termZoneEl.appendChild(termRootTree.el);
    }

    updateZoneCounts();

    const restoreParkedPaneScroll = (tp) => {
      const saved = tp?._parkedScrollState;
      if (!saved || !tp?.term) return;
      try {
        if (saved.atBottom) {
          tp.term.scrollToBottom?.();
        } else if (typeof saved.ydisp === 'number') {
          tp.term.scrollToLine?.(saved.ydisp);
        }
        tp.term._core?.viewport?._sync?.();
      } catch {}
    };

    const nextVisiblePanes = [];
    for (const tp of termPanes.values()) {
      if (tp.tabId === nextTab.id && !tp.isHidden) {
        nextVisiblePanes.push(tp);
        if (!tp.term?.element) {
          tp.boot();
        }
        restoreParkedPaneScroll(tp);
        tp.setOutputPaused?.(false);
        tp.fitTerminal?.(false, { repaint: true });
        tp.ensureHealthyConnection?.({ afterWake: false, forceSync: false, repaint: false });
      }
    }

    updateFileTreeMarkers({ revealActive: false });
    refreshSetHomeButtons();

    if (focus) {
      if (focusedTermPaneId) {
        setFocusZone('terminal', focusedTermPaneId, false);
      } else if (focusedMdPaneId) {
        setFocusZone('markdown', focusedMdPaneId, false);
      } else {
        syncFocusedTerminalTaskHighlight({ scrollCard: false });
      }
    } else {
      syncFocusedTerminalTaskHighlight({ scrollCard: false });
    }

    requestAnimationFrame(() => {
      for (const tp of nextVisiblePanes) {
        restoreParkedPaneScroll(tp);
      }
      fitAllTerminals(false, { repaint: true });
      setTimeout(() => {
        for (const tp of nextVisiblePanes) {
          restoreParkedPaneScroll(tp);
          tp._parkedScrollState = null;
        }
        fitAllTerminals(false, { repaint: true });
      }, 65);
    });

    scheduleSaveWorkspaceState();
    if (announce) {
      const idx = workspaceTabs.indexOf(nextTab);
      showToast(`Pestaña: ${deriveWorkspaceTabDisplayTitle(nextTab, idx)}`);
    }
    return true;
  }

  function createWorkspaceTab({
    id = '',
    title = '',
    customTitle = false,
    switchTo = true,
    spawnDefaultTerm = true,
    cwd = '',
    wslDistro = '',
    instabox = null,
    remoteCwd = ''
  } = {}) {
    commitWorkspaceTabRename({ cancel: false });
    syncActiveTabRecordFromGlobals();

    let tabId = String(id || '').trim();
    if (tabId) {
      const m = /^tab-(\d+)$/.exec(tabId);
      if (m) {
        const n = Number(m[1]);
        if (Number.isFinite(n) && n >= nextTabSeq) nextTabSeq = n + 1;
      }
    } else {
      tabId = `tab-${nextTabSeq++}`;
    }

    // By default (`createWorkspaceTab()` from `+`, `Ctrl+Shift+T`, `Cmd+T`), ALWAYS open in Home
    // (`initCfg.workspaceDir`) unless an explicit external `cwd` / `instabox` / `wslDistro` was passed!
    const hasExplicitTarget = Boolean(
      String(cwd || '').trim() ||
        String(instabox || '').trim() ||
        String(wslDistro || '').trim() ||
        String(remoteCwd || '').trim()
    );
    const spawnSpec = hasExplicitTarget
      ? resolveExternalSpawnSpec({ cwd, wslDistro, instabox, remoteCwd })
      : resolveHomeSpawnSpec();

    const tab = {
      id: tabId,
      title: String(title || '').trim(),
      customTitle: Boolean(customTitle && String(title || '').trim()),
      rootTree: null,
      focusedTermPaneId: null,
      focusedMdPaneId: null,
      zoomedTermPaneId: null
    };
    workspaceTabs.push(tab);

    if (spawnDefaultTerm) {
      const tp = createTerminalPane({
        tabId: tab.id,
        cwd: spawnSpec.cwd,
        explicitCwd: spawnSpec.explicitCwd,
        wslDistro: spawnSpec.wslDistro,
        dedicatedInstabox: spawnSpec.dedicatedInstabox,
        instabox: spawnSpec.instabox,
        remoteCwd: spawnSpec.remoteCwd
      });
      tp.el.style.flex = '1 1 100%';
      tab.rootTree = tp;
      tab.focusedTermPaneId = tp.id;

      if (switchTo) {
        switchWorkspaceTab(tab.id, { focus: true, announce: false });
        requestAnimationFrame(() => {
          termTabsEl
            ?.querySelector(`[data-ws-tab="${CSS.escape(tab.id)}"]`)
            ?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
        });
      } else {
        termParkEl?.appendChild(tp.el);
        tp.boot();
        renderWorkspaceTabBar();
      }
      if (!spawnSpec.dedicatedInstabox) {
        requestPtyPrewarm({ cwd: spawnSpec.cwd, wslDistro: spawnSpec.wslDistro });
      }
    } else if (switchTo) {
      switchWorkspaceTab(tab.id, { focus: true, announce: false });
    } else {
      renderWorkspaceTabBar();
    }

    scheduleSaveWorkspaceState();
    return tab;
  }

  function reorderWorkspaceTabs(tabId, targetIndex) {
    const cleanId = String(tabId || '').trim();
    if (!cleanId || workspaceTabs.length <= 1) return false;
    const fromIdx = workspaceTabs.findIndex((t) => t.id === cleanId);
    if (fromIdx < 0) return false;
    const clampedTo = Math.max(0, Math.min(workspaceTabs.length - 1, Number(targetIndex)));
    if (!Number.isFinite(clampedTo) || fromIdx === clampedTo) return false;
    const [moved] = workspaceTabs.splice(fromIdx, 1);
    workspaceTabs.splice(clampedTo, 0, moved);
    renderWorkspaceTabBar();
    scheduleSaveWorkspaceState();
    return true;
  }

  async function openExternalTabPayload(payload, { switchTo = true } = {}) {
    if (!payload || typeof payload !== 'object') return null;
    const rawCwd = String(payload.cwd || payload.dir || '').trim();
    const rawWsl = String(payload.wslDistro || payload.wsl_distro || '').trim();
    const rawFile = String(payload.file || '').trim();
    const rawSplit = String(payload.split || '').trim();
    const splitDir = payload.horizontal ? 'horizontal' : 'vertical';
    const tab = createWorkspaceTab({
      switchTo,
      spawnDefaultTerm: true,
      cwd: rawCwd,
      wslDistro: rawWsl
    });
    if (rawFile && tab?.focusedTermPaneId) {
      const firstMd = await openMarkdownBeside(tab.focusedTermPaneId, rawFile, {
        direction: splitDir,
        focus: false
      });
      if (rawSplit && rawSplit !== rawFile && firstMd) {
        await splitMarkdownPane(firstMd.id, splitDir, rawSplit);
      }
      if (switchTo && tab.focusedTermPaneId) {
        setFocusZone('terminal', tab.focusedTermPaneId, false);
      }
    }
    return tab;
  }

  function closeWorkspaceTab(tabId, { skipConfirm = false, silent = false } = {}) {
    commitWorkspaceTabRename({ cancel: true });
    if (workspaceTabs.length <= 1) {
      if (!silent) showToast('Se mantiene al menos 1 pestaña abierta');
      return false;
    }
    const idx = workspaceTabs.findIndex((t) => t.id === tabId);
    if (idx < 0) return false;
    const tab = workspaceTabs[idx];

    const tabTerms = Array.from(termPanes.values()).filter(
      (p) => (p.tabId || activeWorkspaceTabId) === tab.id
    );
    const tabMds = Array.from(mdPanes.values()).filter(
      (m) => (m.tabId || activeWorkspaceTabId) === tab.id
    );

    if (!skipConfirm) {
      const hasActiveClaude = tabTerms.some((p) => p.claudeState && p.claudeState !== 'none');
      if (hasActiveClaude) {
        const ok = window.confirm(
          'Esta pestaña tiene una sesión de Claude activa. ¿Deseas cerrar la pestaña y sus terminales?'
        );
        if (!ok) return false;
      }
    }

    if (activeWorkspaceTabId === tab.id) {
      const neighbor = workspaceTabs[idx + 1] || workspaceTabs[idx - 1];
      if (neighbor) {
        switchWorkspaceTab(neighbor.id, { focus: true, announce: false });
      }
    }

    const removeIdx = workspaceTabs.indexOf(tab);
    if (removeIdx >= 0) {
      workspaceTabs.splice(removeIdx, 1);
    }

    const affectedTaskIds = new Set();
    for (const mp of tabMds) {
      mp.dispose?.();
      mp.el.remove();
      mdPanes.delete(mp.id);
    }
    for (const tp of tabTerms) {
      if (tp.taskMeta?.id) affectedTaskIds.add(tp.taskMeta.id);
      fetch('/api/pty/kill', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ sessionId: tp.id })
      }).catch(() => {});
      tp.dispose?.();
      tp.el.remove();
      termPanes.delete(tp.id);
    }
    tab.rootTree?.el?.remove?.();

    for (const tid of affectedTaskIds) {
      reconcilePrimaryTaskTerminal(tid);
      syncTaskCardAfterTermChange(tid);
    }

    refreshSetHomeButtons();
    updateZoneCounts();
    updateFileTreeMarkers({ revealActive: false });
    scheduleSaveWorkspaceState();
    if (!silent) showToast('Pestaña cerrada');
    return true;
  }

  function cycleWorkspaceTab(delta = 1) {
    if (workspaceTabs.length <= 1) return;
    const curIdx = workspaceTabs.findIndex((t) => t.id === activeWorkspaceTabId);
    const base = curIdx >= 0 ? curIdx : 0;
    const next = workspaceTabs[(base + delta + workspaceTabs.length) % workspaceTabs.length];
    if (next) {
      switchWorkspaceTab(next.id, { focus: true, announce: false });
      termTabsEl
        ?.querySelector(`[data-ws-tab="${CSS.escape(next.id)}"]`)
        ?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    }
  }

  let suppressNextTabClickAfterDrag = false;
  if (termTabsEl) {
    bindHorizontalWheel(termTabsEl);

    // Drag-and-drop horizontal tab reordering
    termTabsEl.addEventListener('pointerdown', (e) => {
      if (e.button !== 0 || workspaceTabs.length <= 1) return;
      if (e.target.closest('[data-ws-tab-close], .mdv-term-tab-input')) return;
      const tabEl = e.target.closest('[data-ws-tab]');
      const dragTabId = tabEl?.getAttribute('data-ws-tab');
      if (!tabEl || !dragTabId) return;

      const pointerId = e.pointerId;
      let anchorX = e.clientX;
      let dragging = false;
      let finished = false;

      const onMove = (ev) => {
        if (ev.pointerId !== pointerId || finished) return;
        const dxFromAnchor = ev.clientX - anchorX;
        if (!dragging) {
          if (Math.abs(dxFromAnchor) < 5) return;
          dragging = true;
          commitWorkspaceTabRename({ cancel: false });
          termTabsEl.classList.add('is-reordering');
          tabEl.classList.add('is-dragging');
          try {
            tabEl.setPointerCapture?.(pointerId);
          } catch {}
        }
        ev.preventDefault();

        // Auto-scroll horizontal tab strip near edges
        const stripRect = termTabsEl.getBoundingClientRect();
        if (ev.clientX < stripRect.left + 28) {
          termTabsEl.scrollLeft -= 10;
        } else if (ev.clientX > stripRect.right - 28) {
          termTabsEl.scrollLeft += 10;
        }

        const siblings = Array.from(termTabsEl.querySelectorAll('[data-ws-tab]'));
        let curIdx = siblings.indexOf(tabEl);
        if (curIdx >= 0) {
          let targetIdx = curIdx;
          if (dxFromAnchor > 0) {
            for (let i = curIdx + 1; i < siblings.length; i++) {
              const r = siblings[i].getBoundingClientRect();
              if (ev.clientX > r.left + r.width * 0.5) {
                targetIdx = i;
              } else {
                break;
              }
            }
          } else if (dxFromAnchor < 0) {
            for (let i = curIdx - 1; i >= 0; i--) {
              const r = siblings[i].getBoundingClientRect();
              if (ev.clientX < r.left + r.width * 0.5) {
                targetIdx = i;
              } else {
                break;
              }
            }
          }

          if (targetIdx !== curIdx) {
            const beforeLeft = tabEl.getBoundingClientRect().left;
            const wsFrom = workspaceTabs.findIndex((t) => t.id === dragTabId);
            if (wsFrom >= 0) {
              const [moved] = workspaceTabs.splice(wsFrom, 1);
              workspaceTabs.splice(targetIdx, 0, moved);
            }
            if (targetIdx > curIdx) {
              siblings[targetIdx].insertAdjacentElement('afterend', tabEl);
            } else {
              siblings[targetIdx].insertAdjacentElement('beforebegin', tabEl);
            }
            const afterLeft = tabEl.getBoundingClientRect().left;
            anchorX += afterLeft - beforeLeft;
          }
        }

        const liveDx = ev.clientX - anchorX;
        tabEl.style.transform = `translateX(${Math.round(liveDx)}px)`;
      };

      const onEnd = (ev) => {
        if (ev.pointerId !== pointerId || finished) return;
        finished = true;
        window.removeEventListener('pointermove', onMove);
        window.removeEventListener('pointerup', onEnd);
        window.removeEventListener('pointercancel', onEnd);
        try {
          if (tabEl.hasPointerCapture?.(pointerId)) {
            tabEl.releasePointerCapture(pointerId);
          }
        } catch {}
        if (dragging) {
          suppressNextTabClickAfterDrag = true;
          setTimeout(() => {
            suppressNextTabClickAfterDrag = false;
          }, 0);
          tabEl.style.transform = '';
          tabEl.classList.remove('is-dragging');
          termTabsEl.classList.remove('is-reordering');
          renderWorkspaceTabBar();
          scheduleSaveWorkspaceState();
        }
      };

      window.addEventListener('pointermove', onMove);
      window.addEventListener('pointerup', onEnd);
      window.addEventListener('pointercancel', onEnd);
    });

    termTabsEl.addEventListener('click', (e) => {
      if (suppressNextTabClickAfterDrag) {
        suppressNextTabClickAfterDrag = false;
        e.preventDefault();
        e.stopPropagation();
        return;
      }
      if (e.target.closest('.mdv-term-tab-input')) return;
      const closeBtn = e.target.closest('[data-ws-tab-close]');
      if (closeBtn) {
        e.preventDefault();
        e.stopPropagation();
        const tid = closeBtn.getAttribute('data-ws-tab-close');
        if (tid) closeWorkspaceTab(tid);
        return;
      }
      const tabEl = e.target.closest('[data-ws-tab]');
      if (tabEl) {
        const tid = tabEl.getAttribute('data-ws-tab');
        if (tid) switchWorkspaceTab(tid, { focus: true, announce: false });
      }
    });

    termTabsEl.addEventListener('dblclick', (e) => {
      if (e.target.closest('[data-ws-tab-close]')) return;
      const tabEl = e.target.closest('[data-ws-tab]');
      const tid = tabEl?.getAttribute('data-ws-tab');
      if (tid) {
        e.preventDefault();
        e.stopPropagation();
        startWorkspaceTabRename(tid);
      }
    });

    termTabsEl.addEventListener('contextmenu', (e) => {
      if (e.target.closest('[data-ws-tab-close], .mdv-term-tab-input')) return;
      const tabEl = e.target.closest('[data-ws-tab]');
      const tid = tabEl?.getAttribute('data-ws-tab');
      if (tid) {
        e.preventDefault();
        e.stopPropagation();
        startWorkspaceTabRename(tid);
      }
    });

    termTabsEl.addEventListener('auxclick', (e) => {
      if (e.button !== 1) return;
      const tabEl = e.target.closest('[data-ws-tab]');
      const tid = tabEl?.getAttribute('data-ws-tab');
      if (tid) {
        e.preventDefault();
        e.stopPropagation();
        closeWorkspaceTab(tid);
      }
    });
  }

  termTabAddBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    createWorkspaceTab();
  });

  btnTermNewTabMenu?.addEventListener('click', () => {
    closeTermMoreMenu({ restoreTerminalFocus: false });
    createWorkspaceTab();
  });

  function closeMarkdownPane(paneId) {
    const pane = mdPanes.get(paneId);
    if (!pane) return;
    const paneTabId = pane.tabId || activeWorkspaceTabId;
    const isActTab = paneTabId === activeWorkspaceTabId;
    const sibling = detachPaneFromTermTree(pane);
    pane.dispose?.();
    mdPanes.delete(paneId);

    const remTabTerms = Array.from(termPanes.values()).filter(
      (p) => (p.tabId || activeWorkspaceTabId) === paneTabId
    );
    const remTabMds = Array.from(mdPanes.values()).filter(
      (m) => (m.tabId || activeWorkspaceTabId) === paneTabId
    );

    if (remTabTerms.length === 0 && remTabMds.length === 0) {
      if (workspaceTabs.length > 1) {
        closeWorkspaceTab(paneTabId, { skipConfirm: true, silent: true });
        showToast('Pestaña cerrada');
        return;
      }
      if (isActTab) {
        const fresh = createTerminalPane({ tabId: paneTabId });
        termRootTree = fresh;
        termZoneEl.appendChild(fresh.el);
        focusedTermPaneId = fresh.id;
        fresh.boot();
      }
    }

    if (isActTab && focusedMdPaneId === paneId) {
      focusedMdPaneId = visibleMdPanes()[0]?.id || null;
    } else if (!isActTab) {
      const otherTab = getWorkspaceTabById(paneTabId);
      if (otherTab && otherTab.focusedMdPaneId === paneId) {
        otherTab.focusedMdPaneId = remTabMds[0]?.id || null;
      }
    }

    updateZoneCounts();
    updateFileTreeMarkers();

    if (isActTab && focusZone === 'markdown') {
      if (focusedMdPaneId) {
        setFocusZone('markdown', focusedMdPaneId, false);
      } else {
        const next = firstTermLeaf(sibling) || activeTermPane();
        if (next) setFocusZone('terminal', next.id, false);
      }
    }
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    scheduleSaveWorkspaceState();
    showToast('Panel Markdown cerrado');
  }

  function closeTerminalPane(paneId) {
    const pane = termPanes.get(paneId);
    if (!pane) return;
    const paneTabId = pane.tabId || activeWorkspaceTabId;
    const isActTab = paneTabId === activeWorkspaceTabId;
    const sameTabTerms = Array.from(termPanes.values()).filter(
      (p) => (p.tabId || activeWorkspaceTabId) === paneTabId
    );
    const sameTabMds = Array.from(mdPanes.values()).filter(
      (m) => (m.tabId || activeWorkspaceTabId) === paneTabId
    );

    if (
      workspaceTabs.length <= 1 &&
      !pane.taskMeta &&
      sameTabTerms.length <= 1 &&
      sameTabMds.length === 0
    ) {
      showToast('La vista principal mantiene al menos 1 terminal activa');
      return;
    }

    if (isActTab && zoomedTermPaneId === paneId) {
      zoomedTermPaneId = null;
    } else if (!isActTab) {
      const otherTab = getWorkspaceTabById(paneTabId);
      if (otherTab && otherTab.zoomedTermPaneId === paneId) {
        otherTab.zoomedTermPaneId = null;
      }
    }

    let sibling = null;
    if (!pane.isHidden) {
      sibling = detachPaneFromTermTree(pane);
    } else {
      pane.el.remove();
    }

    const closingTaskId = pane.taskMeta?.id || '';

    fetch('/api/pty/kill', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ sessionId: paneId })
    }).catch(() => {});

    pane.dispose?.();
    termPanes.delete(paneId);

    if (closingTaskId) {
      reconcilePrimaryTaskTerminal(closingTaskId);
    }

    const remTabTerms = Array.from(termPanes.values()).filter(
      (p) => (p.tabId || activeWorkspaceTabId) === paneTabId
    );
    const remTabMds = Array.from(mdPanes.values()).filter(
      (m) => (m.tabId || activeWorkspaceTabId) === paneTabId
    );

    if (remTabTerms.length === 0 && remTabMds.length === 0) {
      if (workspaceTabs.length > 1) {
        closeWorkspaceTab(paneTabId, { skipConfirm: true, silent: true });
        syncTaskCardAfterTermChange(closingTaskId);
        showToast(closingTaskId ? 'Terminal cerrada' : 'Pestaña cerrada');
        return;
      }
      const fresh = createTerminalPane({ tabId: paneTabId });
      if (termRootTree) {
        attachPaneToTermTree(fresh, 'vertical');
      } else {
        termRootTree = fresh;
        termZoneEl.appendChild(fresh.el);
      }
      focusedTermPaneId = fresh.id;
      fresh.boot();
      if (focusZone === 'terminal') setFocusZone('terminal', fresh.id, false);
    } else if (isActTab && focusedTermPaneId === paneId) {
      const next = firstTermLeaf(sibling) || firstTermLeaf(termRootTree);
      focusedTermPaneId = next ? next.id : null;
      if (focusZone === 'terminal') {
        if (next) setFocusZone('terminal', next.id, false);
        else if (focusedMdPaneId) setFocusZone('markdown', focusedMdPaneId, false);
      }
    } else if (!isActTab) {
      const otherTab = getWorkspaceTabById(paneTabId);
      if (otherTab && otherTab.focusedTermPaneId === paneId) {
        const nextOther = firstTermLeaf(sibling) || firstTermLeaf(otherTab.rootTree);
        otherTab.focusedTermPaneId = nextOther ? nextOther.id : null;
      }
    }

    refreshSetHomeButtons();
    updateZoneCounts();
    requestAnimationFrame(() => fitAllTerminals(false, { repaint: true }));
    syncTaskCardAfterTermChange(closingTaskId);
    scheduleSaveWorkspaceState();
    showToast('Terminal cerrada');
  }

  function equalizeTree(node) {
    if (!node || node.type === 'pane') return;
    node.ratio = 0.5;
    applyBranchSizes(node);
    equalizeTree(node.first);
    equalizeTree(node.second);
    if (node === termRootTree) {
      scheduleSaveWorkspaceState();
    }
  }

  // =========================================================================
  // 4-COLUMN SPATIAL FOCUS NAVIGATION (Alt + h / j / k / l)
  // Order: [1. Archivos] <-> [2. Visor MD] <-> (3. Índice visual) <-> [4. Terminales]
  // =========================================================================
  function getNavigableTreeItems() {
    if (!fileListEl) return [];
    const result = [];
    function collectFromUl(ul) {
      for (const li of ul.children) {
        if (li.hidden) continue;
        if (li.classList.contains('mdv-tree-dir')) {
          const det = li.querySelector(':scope > details.mdv-folder-details');
          const sum = det?.querySelector(':scope > summary.mdv-folder-summary');
          if (sum) result.push(sum);
          if (det?.open) {
            const subUl = det.querySelector(':scope > ul');
            if (subUl) collectFromUl(subUl);
          }
        } else if (li.classList.contains('mdv-file-item')) {
          result.push(li);
        }
      }
    }
    collectFromUl(fileListEl);
    return result;
  }

  function setTreeCursor(el) {
    if (treeCursorEl) treeCursorEl.classList.remove('is-tree-cursor');
    treeCursorEl = el || null;
    if (treeCursorEl && focusZone === 'files') {
      treeCursorEl.classList.add('is-tree-cursor');
      treeCursorEl.scrollIntoView({ block: 'nearest' });
    }
  }

  function moveTreeCursor(delta) {
    const items = getNavigableTreeItems();
    if (!items.length) return;
    let curIdx = treeCursorEl ? items.indexOf(treeCursorEl) : -1;
    if (curIdx === -1) {
      const currentFileLi = items.find((el) => el.classList?.contains('is-current'));
      curIdx = currentFileLi ? items.indexOf(currentFileLi) : 0;
    } else {
      curIdx = Math.min(items.length - 1, Math.max(0, curIdx + delta));
    }
    setTreeCursor(items[curIdx]);
  }

  async function activateTreeCursorItem({ openInSplit = false, stayInFiles = false } = {}) {
    if (!treeCursorEl) {
      moveTreeCursor(0);
      if (!treeCursorEl) return;
    }
    if (treeCursorEl.classList.contains('mdv-folder-summary')) {
      const det = treeCursorEl.closest('details.mdv-folder-details');
      if (det) {
        const nextOpen = !det.open;
        det.open = nextOpen;
        if (nextOpen && det.getAttribute('data-loaded') !== '1') {
          await ensureFolderLoaded(det);
        }
      }
      return;
    }
    if (treeCursorEl.classList.contains('mdv-file-item')) {
      const targetPath = treeCursorEl.getAttribute('data-file-path');
      if (!targetPath) return;
      if (openInSplit) {
        await splitMarkdownPane(focusedMdPaneId, 'vertical', targetPath);
        if (stayInFiles) setFocusZone('files', null, false);
      } else {
        const md = activeMdPane();
        if (md) {
          await loadDocumentInPane(md.id, targetPath, { pushState: true });
          if (!stayInFiles) {
            setFocusZone('markdown', md.id, false);
          } else {
            const refreshed = fileListEl?.querySelector(`.mdv-file-item[data-file-path="${CSS.escape(targetPath)}"]`);
            setTreeCursor(refreshed);
          }
        }
      }
    }
  }

  function getActiveTerminalTaskId() {
    if (!focusedTermPaneId) return null;
    const tp = termPanes.get(focusedTermPaneId);
    if (!tp || isPaneEffectivelyHidden(tp)) return null;
    return tp.taskMeta?.id || tp.worktreeMeta?.taskId || null;
  }

  function syncFocusedTerminalTaskHighlight({ scrollCard = false } = {}) {
    const activeTaskId = getActiveTerminalTaskId();
    const zoneIsTerm = focusZone === 'terminal';
    if (cuTaskListEl) {
      cuTaskListEl.querySelectorAll('.mdv-cu-task-item').forEach((li) => {
        const tid = li.getAttribute('data-cu-task-id');
        const isMatch = Boolean(activeTaskId && tid === activeTaskId);
        li.classList.toggle('is-term-focused', isMatch);
        li.classList.toggle('is-term-zone-live', isMatch && zoneIsTerm);
        const pill = li.querySelector('[data-cu-focus-pill]');
        if (pill) pill.hidden = !isMatch;
        if (
          isMatch &&
          scrollCard &&
          activeSideTab === 'clickup' &&
          !document.body.classList.contains('hide-side-zone')
        ) {
          li.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
        }
      });
    }
    if (gcalListEl) {
      gcalListEl.querySelectorAll('.mdv-gcal-item').forEach((li) => {
        const key = li.getAttribute('data-gcal-item-key');
        const isMatch = Boolean(activeTaskId && key === activeTaskId);
        li.classList.toggle('is-term-focused', isMatch);
        li.classList.toggle('is-term-zone-live', isMatch && zoneIsTerm);
        const pill = li.querySelector('[data-cu-focus-pill]');
        if (pill) pill.hidden = !isMatch;
        if (
          isMatch &&
          scrollCard &&
          activeSideTab === 'calendar' &&
          !document.body.classList.contains('hide-side-zone')
        ) {
          li.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
        }
      });
    }
    if (gmailListEl) {
      gmailListEl.querySelectorAll('.mdv-gmail-item').forEach((li) => {
        const key = li.getAttribute('data-gmail-item-key');
        const isMatch = Boolean(activeTaskId && key === activeTaskId);
        li.classList.toggle('is-term-focused', isMatch);
        li.classList.toggle('is-term-zone-live', isMatch && zoneIsTerm);
        const pill = li.querySelector('[data-cu-focus-pill]');
        if (pill) pill.hidden = !isMatch;
        if (
          isMatch &&
          scrollCard &&
          activeSideTab === 'mail' &&
          !document.body.classList.contains('hide-side-zone')
        ) {
          li.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
        }
      });
    }
    if (ghListEl) {
      ghListEl.querySelectorAll('.mdv-gh-item').forEach((li) => {
        const key = li.getAttribute('data-gh-item-key');
        const isMatch = Boolean(activeTaskId && key === activeTaskId);
        li.classList.toggle('is-term-focused', isMatch);
        li.classList.toggle('is-term-zone-live', isMatch && zoneIsTerm);
        const pill = li.querySelector('[data-cu-focus-pill]');
        if (pill) pill.hidden = !isMatch;
        if (
          isMatch &&
          scrollCard &&
          activeSideTab === 'github' &&
          !document.body.classList.contains('hide-side-zone')
        ) {
          li.scrollIntoView({ block: 'nearest', behavior: 'smooth' });
        }
      });
    }
  }

  function setFocusZone(zone, targetPaneId = null, announce = true) {
    if (zone === 'files') zone = 'terminal'; // v2.8: ya no existe el árbol de archivos lateral
    focusZone = zone;

    // Clear previous focus visuals
    sidebarFilesEl?.classList.remove('is-zone-focused');
    tabClickupPanelEl?.classList.remove('is-zone-focused');
    tabCalendarPanelEl?.classList.remove('is-zone-focused');
    tabMailPanelEl?.classList.remove('is-zone-focused');
    tabGithubPanelEl?.classList.remove('is-zone-focused');
    btnFocusTermZone?.classList.toggle('is-active', zone === 'terminal');
    termTabBarEl?.classList.toggle('is-zone-active', zone === 'terminal' || zone === 'markdown');
    if (zone !== 'files' && treeCursorEl) treeCursorEl.classList.remove('is-tree-cursor');
    for (const mp of mdPanes.values()) {
      mp.section.classList.remove('is-zone-focused');
    }
    for (const tp of termPanes.values()) {
      tp.section.classList.remove('is-zone-focused');
      const isTargetTerm = zone === 'terminal' && tp.id === (targetPaneId || focusedTermPaneId);
      if (tp.term) {
        const nextBlink = isTargetTerm && !isPaneEffectivelyHidden(tp);
        if (tp.term.options.cursorBlink !== nextBlink) {
          tp.term.options.cursorBlink = nextBlink;
        }
      }
      if (!isTargetTerm && document.activeElement && tp.mountEl?.contains(document.activeElement)) {
        tp.term?.blur?.();
      }
    }

    if (zone === 'terminal') {
      const tp = termPanes.get(targetPaneId) || activeTermPane();
      if (!tp) return;
      if (tp.tabId && tp.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(tp.tabId, { focus: false, announce: false });
      }
      const changedFocus = focusedTermPaneId !== tp.id;
      focusedTermPaneId = tp.id;
      syncActiveTabRecordFromGlobals();
      for (const [id, p] of termPanes.entries()) {
        p.section.classList.toggle('is-focused', id === tp.id);
      }
      tp.section.classList.add('is-zone-focused');
      if (tp.bgDone) {
        tp.bgDone = false;
        syncPaneActivityBadge(tp);
      }
      if (tp.taskMeta?.id && !tp.worktreeMeta && !tp.isHidden) {
        if (reconcilePrimaryTaskTerminal(tp.taskMeta.id, { preferredPaneId: tp.id })) {
          syncSingleTaskCardTermBadge(tp.taskMeta.id);
        }
      }
      refreshSetHomeButtons();
      syncWslTopbarLabel();
      syncBackgroundActivityUi();
      renderWorkspaceTabBar();
      syncFocusedTerminalTaskHighlight({ scrollCard: changedFocus });
      if (changedFocus) {
        scheduleSaveWorkspaceState();
      }
      if (vimPosEl) vimPosEl.textContent = 'TERM';
      if (!tp.isHidden) {
        tp.term?.focus?.();
      } else {
        requestAnimationFrame(() => tp.term?.focus());
      }
      if (announce) showToast('Foco: Terminal principal');
      return;
    }

    refreshSetHomeButtons();
    syncBackgroundActivityUi();
    syncFocusedTerminalTaskHighlight({ scrollCard: false });

    if (zone === 'clickup') {
      if (activeSideTab !== 'clickup') switchSideTab('clickup', { announce: false });
      if (document.activeElement?.closest('.xterm')) document.activeElement.blur();
      tabClickupPanelEl?.classList.add('is-zone-focused');
      if (vimPosEl) vimPosEl.textContent = 'CLICKUP';
      if (announce) showToast('Foco: Clickup');
      return;
    }

    if (zone === 'calendar') {
      if (activeSideTab !== 'calendar') switchSideTab('calendar', { announce: false });
      if (document.activeElement?.closest('.xterm')) document.activeElement.blur();
      tabCalendarPanelEl?.classList.add('is-zone-focused');
      if (vimPosEl) vimPosEl.textContent = 'CALENDAR';
      if (announce) showToast('Foco: Google Calendar');
      return;
    }

    if (zone === 'mail') {
      if (activeSideTab !== 'mail') switchSideTab('mail', { announce: false });
      if (document.activeElement?.closest('.xterm')) document.activeElement.blur();
      tabMailPanelEl?.classList.add('is-zone-focused');
      if (vimPosEl) vimPosEl.textContent = 'MAIL';
      if (announce) showToast('Foco: Gmail');
      return;
    }

    if (zone === 'github') {
      if (activeSideTab !== 'github') switchSideTab('github', { announce: false });
      if (document.activeElement?.closest('.xterm')) document.activeElement.blur();
      tabGithubPanelEl?.classList.add('is-zone-focused');
      if (vimPosEl) vimPosEl.textContent = 'GITHUB';
      if (announce) showToast('Foco: GitHub');
      return;
    }

    if (zone === 'files' && false) {
      if (document.body.classList.contains('hide-files')) {
        document.body.classList.remove('hide-files');
        btnFiles?.classList.add('is-active');
        localStorage.setItem('mdv-hide-files', '0');
      }
      if (document.activeElement?.closest('.xterm')) document.activeElement.blur();
      sidebarFilesEl?.classList.add('is-zone-focused');
      const items = getNavigableTreeItems();
      const validExisting = treeCursorEl && items.includes(treeCursorEl) ? treeCursorEl : null;
      setTreeCursor(validExisting || items.find((el) => el.classList?.contains('is-current')) || items[0] || null);
      if (vimPosEl) vimPosEl.textContent = 'FILES';
      if (announce) showToast('Foco: Archivos MD');
      return;
    }

    if (zone === 'markdown') {
      if (document.activeElement?.closest('.xterm')) document.activeElement.blur();
      const mp = mdPanes.get(targetPaneId) || activeMdPane();
      if (!mp) return;
      if (mp.tabId && mp.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(mp.tabId, { focus: false, announce: false });
      }
      focusedMdPaneId = mp.id;
      syncActiveTabRecordFromGlobals();
      renderWorkspaceTabBar();
      for (const [id, p] of mdPanes.entries()) {
        p.section.classList.toggle('is-focused', id === mp.id);
      }
      mp.section.classList.add('is-zone-focused');
      if (fileNameEl) fileNameEl.textContent = mdDisplayName(mp.relPath || mp.filePath.split('/').pop() || 'Sin .md');
      renderToc(mp.toc);
      refreshHeadings(mp);
      onMarkdownPaneScroll(mp);
      updateFileTreeMarkers();
      if (lastQuery) highlightQuery(lastQuery);
      if (announce) showToast(`Foco: ${mp.relPath || 'Markdown'}`);
    }
  }

  function findNeighborInMap(curPane, paneMap, dir) {
    if (paneMap !== mdPanes && zoomedTermPaneId) return null;
    const curRect = curPane.section.getBoundingClientRect();
    let best = null;
    let bestDist = Infinity;
    let bestOverlap = -1;

    for (const cand of paneMap.values()) {
      if (cand.id === curPane.id || cand.isHidden) continue;
      const r = cand.section.getBoundingClientRect();
      if (r.width < 10 || r.height < 10) continue;

      if (dir === 'left' && r.right <= curRect.left + 10) {
        const overlap = Math.min(r.bottom, curRect.bottom) - Math.max(r.top, curRect.top);
        const dist = Math.max(0, curRect.left - r.right);
        if (overlap > 12 && (dist < bestDist - 4 || (Math.abs(dist - bestDist) <= 4 && overlap > bestOverlap))) {
          bestDist = dist;
          bestOverlap = overlap;
          best = cand;
        }
      } else if (dir === 'right' && r.left >= curRect.right - 10) {
        const overlap = Math.min(r.bottom, curRect.bottom) - Math.max(r.top, curRect.top);
        const dist = Math.max(0, r.left - curRect.right);
        if (overlap > 12 && (dist < bestDist - 4 || (Math.abs(dist - bestDist) <= 4 && overlap > bestOverlap))) {
          bestDist = dist;
          bestOverlap = overlap;
          best = cand;
        }
      } else if (dir === 'up' && r.bottom <= curRect.top + 10) {
        const overlap = Math.min(r.right, curRect.right) - Math.max(r.left, curRect.left);
        const dist = Math.max(0, curRect.top - r.bottom);
        if (overlap > 12 && (dist < bestDist - 4 || (Math.abs(dist - bestDist) <= 4 && overlap > bestOverlap))) {
          bestDist = dist;
          bestOverlap = overlap;
          best = cand;
        }
      } else if (dir === 'down' && r.top >= curRect.bottom - 10) {
        const overlap = Math.min(r.right, curRect.right) - Math.max(r.left, curRect.left);
        const dist = Math.max(0, r.top - curRect.bottom);
        if (overlap > 12 && (dist < bestDist - 4 || (Math.abs(dist - bestDist) <= 4 && overlap > bestOverlap))) {
          bestDist = dist;
          bestOverlap = overlap;
          best = cand;
        }
      }
    }
    return best;
  }

  function pickEdgePane(paneMap, edge, refRect = null) {
    if (paneMap === termPanes && zoomedTermPaneId) {
      const zPane = termPanes.get(zoomedTermPaneId);
      if (zPane && !zPane.isHidden) return zPane;
    }
    const list = Array.from(paneMap.values()).filter(
      (p) => !p.isHidden && p.section.getBoundingClientRect().width > 10
    );
    if (!list.length) return null;
    list.sort((a, b) => {
      const ra = a.section.getBoundingClientRect();
      const rb = b.section.getBoundingClientRect();
      const primary = edge === 'leftmost' ? ra.left - rb.left : rb.right - ra.right;
      if (Math.abs(primary) > 8) return primary;
      if (refRect) {
        const oa = Math.min(ra.bottom, refRect.bottom) - Math.max(ra.top, refRect.top);
        const ob = Math.min(rb.bottom, refRect.bottom) - Math.max(rb.top, refRect.top);
        return ob - oa;
      }
      return ra.top - rb.top;
    });
    return list[0];
  }

  function handleSpatialFocusNavigation(dir) {
    if (document.activeElement?.matches('input, select')) {
      document.activeElement.blur();
    }

    // Zona principal (terminales + paneles Markdown) -> derecha: panel lateral [Clickup | Calendar | Mail]
    const focusSideZone = () => {
      if (document.body.classList.contains('hide-side-zone')) {
        toggleSideZone(false);
      }
      setFocusZone(SIDE_TABS.includes(activeSideTab) ? activeSideTab : 'clickup');
    };
    if (focusZone === 'terminal') {
      const curTerm = activeTermPane();
      if (!curTerm) return;
      const neighbor = findNeighborInMap(curTerm, treePaneMap(), dir);
      if (neighbor) {
        if (neighbor.kind === 'markdown') setFocusZone('markdown', neighbor.id);
        else setFocusZone('terminal', neighbor.id);
        return;
      }
      if (dir === 'right') focusSideZone();
      return;
    }

    if (
      focusZone === 'clickup' ||
      focusZone === 'calendar' ||
      focusZone === 'mail' ||
      focusZone === 'github'
    ) {
      if (dir === 'left') {
        const targetEdge = pickEdgePane(treePaneMap(), 'rightmost') || activeTermPane();
        if (targetEdge) {
          if (targetEdge.kind === 'markdown') setFocusZone('markdown', targetEdge.id);
          else setFocusZone('terminal', targetEdge.id);
        }
      } else if (dir === 'right') {
        const curIdx = SIDE_TABS.indexOf(activeSideTab);
        const nextTab = SIDE_TABS[(curIdx + 1) % SIDE_TABS.length];
        switchSideTab(nextTab, { focusTab: true });
      } else if (dir === 'down') {
        if (focusZone === 'clickup') moveClickUpSelection(1);
        else if (focusZone === 'calendar') moveGoogleCalendarSelection(1);
        else if (focusZone === 'mail') moveGmailSelection(1);
        else moveGitHubSelection(1);
      } else if (dir === 'up') {
        if (focusZone === 'clickup') moveClickUpSelection(-1);
        else if (focusZone === 'calendar') moveGoogleCalendarSelection(-1);
        else if (focusZone === 'mail') moveGmailSelection(-1);
        else moveGitHubSelection(-1);
      }
      return;
    }

    if (focusZone === 'markdown') {
      const curMd = activeMdPane();
      if (!curMd) return;
      const neighbor = findNeighborInMap(curMd, treePaneMap(), dir);
      if (neighbor) {
        if (neighbor.kind === 'markdown') setFocusZone('markdown', neighbor.id);
        else setFocusZone('terminal', neighbor.id);
        return;
      }
      if (dir === 'right') focusSideZone();
    }
  }

  function toggleSyncScroll() {
    syncScroll = !syncScroll;
    updateZoneCounts();
    showToast(syncScroll ? 'Scroll sincronizado: ON' : 'Scroll sincronizado: OFF');
  }

  // Topbar & Side Panel bindings
  const savedTheme = localStorage.getItem('mdv-theme') || initCfg.defaultTheme || 'tokyo';
  applyTheme(savedTheme, false);

  if (localStorage.getItem('mdv-wide') === '1') {
    document.body.classList.add('wide-mode');
    btnWide?.classList.add('is-active');
  }
  if (!initCfg.dirMode && localStorage.getItem('mdv-hide-files') === '1') {
    document.body.classList.add('hide-files');
    btnFiles?.classList.remove('is-active');
  }
  if (localStorage.getItem('mdv-hide-side') === '1' && !initCfg.splitFile) {
    document.body.classList.add('hide-side-zone');
  }

  sidebarFilesEl?.addEventListener('pointerdown', (e) => {
    if (e.target.closest('input, button')) return;
    if (focusZone !== 'files') setFocusZone('files', null, false);
  });

  tabClickupPanelEl?.addEventListener('pointerdown', (e) => {
    if (focusZone !== 'clickup' && !e.target.closest('button, a')) {
      setFocusZone('clickup', null, false);
    }
  });

  tabCalendarPanelEl?.addEventListener('pointerdown', (e) => {
    if (focusZone !== 'calendar' && !e.target.closest('button, a')) {
      setFocusZone('calendar', null, false);
    }
  });

  tabMailPanelEl?.addEventListener('pointerdown', (e) => {
    if (focusZone !== 'mail' && !e.target.closest('button, a')) {
      setFocusZone('mail', null, false);
    }
  });

  tabGithubPanelEl?.addEventListener('pointerdown', (e) => {
    if (focusZone !== 'github' && !e.target.closest('button, a')) {
      setFocusZone('github', null, false);
    }
  });

  document.querySelectorAll('[data-side-tab]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tab = btn.getAttribute('data-side-tab');
      switchSideTab(tab, { focusTab: true });
    });
  });

  document.querySelectorAll('[data-top-tab]').forEach((btn) => {
    btn.addEventListener('click', () => {
      const tab = btn.getAttribute('data-top-tab');
      const sideHidden = document.body.classList.contains('hide-side-zone');
      if (!sideHidden && activeSideTab === tab) {
        toggleSideZone(true);
      } else {
        switchSideTab(tab, { focusTab: true });
      }
    });
  });

  if (wslSelect) {
    syncWslControlsUi();
    wslCombobox = createMdvCombobox(wslSelect, {
      kind: 'wsl',
      searchable: false,
      getDynamicHint(val) {
        const d = findInstalledWslDistro(val);
        if (!d) return '';
        return d.isDefault ? `WSL ${d.version || 2} · Def.` : `WSL ${d.version || 2}`;
      }
    });
    syncWslControlsUi();
    wslSelect.addEventListener('change', (e) => {
      selectWslDistro(e.target.value, { switchActivePane: true });
    });
  }
  if (uiScaleSelect) uiScaleSelect.value = String(uiScale);
  uiScaleCombobox = createMdvCombobox(uiScaleSelect, {
    kind: 'uiscale',
    searchable: false,
    getDynamicHint(val) {
      if (val === '80') return 'Compacto';
      if (val === '100') return 'Normal';
      if (val === '125') return 'Grande';
      if (val === '135') return 'Extra';
      return '';
    }
  });
  if (fontPtSelect) fontPtSelect.value = String(fontPt);
  fontPtCombobox = createMdvCombobox(fontPtSelect, {
    kind: 'fontsize',
    searchable: false
  });
  if (termFontSelect) termFontSelect.value = currentTermFontKey;
  termFontCombobox = createMdvCombobox(termFontSelect, {
    kind: 'font',
    filterPlaceholder: 'Filtrar fuente...'
  });
  if (tabNamingSelect) tabNamingSelect.value = currentTabNamingMode;
  tabNamingCombobox = createMdvCombobox(tabNamingSelect, {
    kind: 'tabnaming',
    searchable: false
  });
  themeCombobox = createMdvCombobox(themeSelect, {
    kind: 'theme',
    filterPlaceholder: 'Filtrar tema...'
  });
  cuTeamCombobox = createMdvCombobox(cuTeamSelect, {
    kind: 'workspace',
    filterPlaceholder: 'Filtrar workspace...'
  });
  if (cuAreaSelect) cuAreaSelect.value = cuState.areaFilter || 'all';
  cuAreaCombobox = createMdvCombobox(cuAreaSelect, {
    kind: 'area',
    filterPlaceholder: 'Filtrar área...',
    getDynamicHint(val) {
      const base = getAreaBasePipelineTasks();
      if (val === 'all') return String(base.length);
      if (val === 'unclassified') {
        return String(base.filter((t) => !Array.isArray(t.areas) || t.areas.length === 0).length);
      }
      return String(base.filter((t) => Array.isArray(t.areas) && t.areas.includes(val)).length);
    }
  });
  if (cuGroupSelect) cuGroupSelect.value = cuState.groupBy || 'status';
  cuGroupCombobox = createMdvCombobox(cuGroupSelect, {
    kind: 'groupby',
    searchable: false,
    getDynamicHint(val) {
      if (val === 'status') return 'Defecto';
      if (val === 'assignee') {
        const scoped = getScopedPipelineTasks();
        const assignees = new Set(scoped.map((t) => getClickUpTaskAssigneeInfo(t).key));
        return assignees.size > 0 ? String(assignees.size) : '';
      }
      if (val === 'creator') {
        const scoped = getScopedPipelineTasks();
        const creators = new Set(scoped.map((t) => getClickUpTaskCreatorInfo(t).key));
        return creators.size > 0 ? String(creators.size) : '';
      }
      return '';
    }
  });
  if (gcalRangeSelect) {
    gcalRangeSelect.value = googleState.calendar.range || 'upcoming';
    gcalRangeCombobox = createMdvCombobox(gcalRangeSelect, {
      kind: 'gcalrange',
      searchable: false
    });
  }
  if (gmailFilterSelect) {
    gmailFilterSelect.value = googleState.gmail.filter || 'inbox';
    gmailFilterCombobox = createMdvCombobox(gmailFilterSelect, {
      kind: 'gmailfilter',
      searchable: false
    });
  }
  if (ghProjectSelect) {
    ghProjectCombobox = createMdvCombobox(ghProjectSelect, {
      kind: 'ghproject',
      filterPlaceholder: 'Filtrar proyecto...',
      getDynamicHint(val) {
        const base = getGitHubPrFilteredBranches();
        if (val === 'all') return String(base.length);
        return String(base.filter((b) => b.repoFullName === val).length);
      }
    });
  }
  if (ghPrFilterSelect) {
    ghPrFilterSelect.value = ghState.prFilter || 'active';
    ghPrFilterCombobox = createMdvCombobox(ghPrFilterSelect, {
      kind: 'ghprfilter',
      searchable: false,
      getDynamicHint(val) {
        const allBr = getMergedAllGitHubBranches().filter(
          (b) => ghState.projectFilter === 'all' || b.repoFullName === ghState.projectFilter
        );
        if (val === 'active') return String(allBr.filter((b) => !b.isDefault).length);
        if (val === 'with_pr') {
          return String(allBr.filter((b) => !b.isDefault && b.pr && b.pr.state === 'OPEN').length);
        }
        if (val === 'without_pr') {
          return String(allBr.filter((b) => !b.isDefault && !b.pr).length);
        }
        return String(allBr.length);
      }
    });
  }
  uiScaleSelect?.addEventListener('change', (e) => applyUiScale(Number(e.target.value), true));
  fontPtSelect?.addEventListener('change', (e) => applyFontPt(Number(e.target.value), true));
  termFontSelect?.addEventListener('change', (e) => applyTermFont(e.target.value, true));
  tabNamingSelect?.addEventListener('change', (e) => applyTabNamingMode(e.target.value, true));
  themeSelect?.addEventListener('change', (e) => applyTheme(e.target.value, true));

  // =========================================================================
  // OPTIONAL BOTTOM-RIGHT NOW-PLAYING MUSIC CONTROLS WIDGET
  // =========================================================================
  const musicState = {
    enabled: (() => {
      const saved = localStorage.getItem('mdv-music-widget');
      if (saved === '1') return true;
      if (saved === '0') return false;
      return Boolean(initCfg.defaultMusicWidget);
    })(),
    collapsed: localStorage.getItem('mdv-music-collapsed') === '1',
    hasSession: false,
    playing: false,
    status: 'stopped',
    title: '',
    artist: '',
    album: '',
    sourceApp: '',
    positionSec: 0,
    durationSec: 0,
    lastSyncAt: 0
  };
  let musicPollTimer = 0;
  let musicTickTimer = 0;
  let musicPollInFlight = false;
  let musicControlInFlight = false;
  let musicActionSeq = 0;
  let musicHoldStateUntil = 0;

  function updateMusicProgressDom() {
    if (!musicProgressBarEl) return;
    const dur = musicState.durationSec;
    if (!(dur > 0) || !musicState.title) {
      musicProgressBarEl.style.width = '0%';
      return;
    }
    let pos = musicState.positionSec;
    if (musicState.playing && musicState.lastSyncAt > 0) {
      pos += (Date.now() - musicState.lastSyncAt) / 1000;
    }
    const pct = Math.max(0, Math.min(100, (pos / dur) * 100));
    musicProgressBarEl.style.width = `${pct.toFixed(1)}%`;
  }

  function renderNowPlayingState(data, { fromControlAction = '' } = {}) {
    if (!data || typeof data !== 'object') return;
    if (typeof data.hasSession === 'boolean') {
      musicState.hasSession = data.hasSession;
    }
    const now = Date.now();
    if (fromControlAction && data.didAct === false && !data.hasSession) {
      musicHoldStateUntil = 0;
    }
    const holdActive = !fromControlAction && now < musicHoldStateUntil;
    if (fromControlAction === 'play' && data.didAct !== false) {
      musicState.playing = true;
      musicState.status = 'playing';
    } else if (fromControlAction === 'pause' && data.didAct !== false) {
      musicState.playing = false;
      musicState.status = 'paused';
    } else if (!holdActive) {
      musicState.playing = Boolean(data.playing);
      musicState.status = String(data.status || (musicState.playing ? 'playing' : 'stopped'));
    }
    musicState.title = String(data.title || '').trim();
    musicState.artist = String(data.artist || '').trim();
    musicState.album = String(data.album || '').trim();
    musicState.sourceApp = String(data.sourceApp || '').trim();
    musicState.positionSec = Math.max(0, Number(data.positionSec || 0));
    musicState.durationSec = Math.max(0, Number(data.durationSec || 0));
    musicState.lastSyncAt = now;

    if (!musicWidgetEl) return;
    const hasTrack = Boolean(musicState.title);
    musicWidgetEl.classList.toggle('is-playing', musicState.playing);
    musicWidgetEl.classList.toggle('has-track', hasTrack);

    if (musicTitleEl) {
      musicTitleEl.textContent = hasTrack
        ? musicState.title
        : musicState.playing
          ? 'Reproduciendo'
          : 'Sin reproducción';
    }
    if (musicArtistEl) {
      musicArtistEl.textContent = musicState.artist;
      musicArtistEl.hidden = !hasTrack || !musicState.artist;
    }

    const tipParts = [];
    if (hasTrack) {
      tipParts.push(musicState.artist ? `${musicState.title} — ${musicState.artist}` : musicState.title);
      if (musicState.album) tipParts.push(`Álbum: ${musicState.album}`);
    } else {
      tipParts.push(musicState.playing ? 'Audio en reproducción' : 'Sin pista activa detectada');
    }
    if (musicState.sourceApp) {
      tipParts.push(`Fuente: ${musicState.sourceApp}`);
    }
    const fullTip = tipParts.join(' · ');
    if (musicTitleEl) musicTitleEl.title = fullTip;
    if (musicCollapseBtn) {
      musicCollapseBtn.title = musicState.collapsed
        ? `Expandir info (${fullTip})`
        : `Minimizar a controles compactos (${fullTip})`;
    }
    updateMusicProgressDom();
  }

  async function pollNowPlaying() {
    if (
      !musicState.enabled ||
      document.visibilityState === 'hidden' ||
      musicPollInFlight ||
      musicControlInFlight
    ) {
      return;
    }
    const seqAtStart = musicActionSeq;
    musicPollInFlight = true;
    try {
      const res = await fetch('/api/media/now-playing', { cache: 'no-store' });
      if (res.ok && seqAtStart === musicActionSeq && !musicControlInFlight) {
        const data = await res.json();
        renderNowPlayingState(data);
      }
    } catch {
    } finally {
      musicPollInFlight = false;
    }
  }

  async function sendMusicControlAction(rawAction) {
    if (!rawAction) return;
    const action =
      rawAction === 'play_pause' ? (musicState.playing ? 'pause' : 'play') : rawAction;
    const seq = ++musicActionSeq;

    if (action === 'play' || action === 'pause') {
      const nextPlaying = action === 'play';
      musicState.playing = nextPlaying;
      musicState.status = nextPlaying ? 'playing' : 'paused';
      musicState.lastSyncAt = Date.now();
      musicHoldStateUntil = Date.now() + 2400;
      musicWidgetEl?.classList.toggle('is-playing', musicState.playing);
      updateMusicProgressDom();
    } else {
      musicHoldStateUntil = Date.now() + 900;
    }

    musicControlInFlight = true;
    try {
      const res = await fetch('/api/media/control', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action })
      });
      if (res.ok && seq === musicActionSeq) {
        const data = await res.json();
        renderNowPlayingState(data, { fromControlAction: action });
      }
    } catch {
    } finally {
      if (seq === musicActionSeq) {
        musicControlInFlight = false;
      }
    }
    setTimeout(() => {
      if (musicState.enabled && seq === musicActionSeq) {
        pollNowPlaying();
      }
    }, 950);
  }

  function stopMusicPolling() {
    if (musicPollTimer) {
      clearInterval(musicPollTimer);
      musicPollTimer = 0;
    }
    if (musicTickTimer) {
      clearInterval(musicTickTimer);
      musicTickTimer = 0;
    }
  }

  function startMusicPolling() {
    stopMusicPolling();
    if (!musicState.enabled) return;
    pollNowPlaying();
    musicPollTimer = setInterval(() => {
      if (musicState.enabled && document.visibilityState !== 'hidden') {
        pollNowPlaying();
      }
    }, 3200);
    musicTickTimer = setInterval(() => {
      if (musicState.enabled && musicState.playing && document.visibilityState !== 'hidden') {
        updateMusicProgressDom();
      }
    }, 1000);
  }

  function syncMusicWidgetUi() {
    document.body.classList.toggle('has-music-widget', musicState.enabled);
    if (musicWidgetEl) {
      musicWidgetEl.hidden = !musicState.enabled;
      musicWidgetEl.classList.toggle('is-collapsed', musicState.collapsed);
    }
    if (btnToggleMusicWidget) {
      btnToggleMusicWidget.setAttribute('aria-checked', musicState.enabled ? 'true' : 'false');
    }
    if (musicTogglePillEl) {
      musicTogglePillEl.textContent = musicState.enabled ? 'On' : 'Off';
      musicTogglePillEl.classList.toggle('is-on', musicState.enabled);
    }
  }

  function setMusicWidgetEnabled(nextEnabled, { announce = true } = {}) {
    musicState.enabled = Boolean(nextEnabled);
    localStorage.setItem('mdv-music-widget', musicState.enabled ? '1' : '0');
    syncMusicWidgetUi();
    if (musicState.enabled) {
      startMusicPolling();
    } else {
      stopMusicPolling();
    }
    if (announce) {
      savePrefs({ music_widget: musicState.enabled });
      showToast(
        musicState.enabled
          ? 'Controles de música activados'
          : 'Controles de música ocultos (actívalos en ⚙)'
      );
    }
  }

  btnToggleMusicWidget?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    setMusicWidgetEnabled(!musicState.enabled, { announce: true });
  });

  musicCollapseBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    musicState.collapsed = !musicState.collapsed;
    localStorage.setItem('mdv-music-collapsed', musicState.collapsed ? '1' : '0');
    syncMusicWidgetUi();
    renderNowPlayingState(musicState);
    if (focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  });

  musicHideBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    setMusicWidgetEnabled(false, { announce: true });
    if (focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  });

  musicWidgetEl?.addEventListener('click', (e) => {
    const actBtn = e.target.closest('[data-music-action]');
    if (!actBtn) return;
    e.preventDefault();
    e.stopPropagation();
    const action = actBtn.getAttribute('data-music-action');
    sendMusicControlAction(action);
    if (focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  });

  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && musicState.enabled) {
      pollNowPlaying();
    }
  });

  // =========================================================================
  // OPTIONAL BOTTOM-RIGHT RESIZABLE MINI BROWSER & YOUTUBE FULL-BLEED VIEWER
  // =========================================================================
  function parseYouTubeStartSeconds(rawVal) {
    const s = String(rawVal || '').trim().toLowerCase();
    if (!s) return 0;
    if (/^\d+$/.test(s)) return Number(s);
    let total = 0;
    const h = s.match(/(\d+)h/);
    const m = s.match(/(\d+)m/);
    const sec = s.match(/(\d+)s/);
    if (h) total += Number(h[1]) * 3600;
    if (m) total += Number(m[1]) * 60;
    if (sec) total += Number(sec[1]);
    return total;
  }

  function looksLikeDirectWebUrlOrHost(raw) {
    const s = String(raw || '').trim();
    if (!s || /\s/.test(s)) return false;
    if (/^https?:\/\//i.test(s)) return true;
    if (/^(localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\])(?::\d+)?(?:\/|$)/i.test(s)) return true;
    if (/^\d{1,3}(?:\.\d{1,3}){3}(?::\d+)?(?:\/|$)/.test(s)) return true;
    return /^[a-z0-9-]+(?:\.[a-z0-9-]+)+(?::\d+)?(?:\/.*)?$/i.test(s);
  }

  function resolveMiniBrowserTarget(
    rawInput,
    { autoplay = true, nativeWebview = false } = {}
  ) {
    const trimmed = String(rawInput || '').trim();
    if (!trimmed) {
      return {
        kind: 'home',
        raw: '',
        label: 'YouTube / Mini Web',
        embedUrl: '',
        nativeUrl: '',
        externalUrl: 'https://www.youtube.com',
        isMediaEmbed: false
      };
    }

    if (/^yt:\s*/i.test(trimmed)) {
      const q = trimmed.replace(/^yt:\s*/i, '').trim();
      return {
        kind: q ? 'yt_search' : 'home',
        raw: trimmed,
        query: q,
        label: q ? `YouTube: ${q}` : 'YouTube',
        embedUrl: '',
        nativeUrl: '',
        externalUrl: q
          ? `https://www.youtube.com/results?search_query=${encodeURIComponent(q)}`
          : 'https://www.youtube.com',
        isMediaEmbed: false
      };
    }

    if (looksLikeDirectWebUrlOrHost(trimmed)) {
      const normalizedUrl = /^https?:\/\//i.test(trimmed)
        ? trimmed
        : /^(localhost|127\.0\.0\.1|0\.0\.0\.0|\[::1\]|\d{1,3}(?:\.\d{1,3}){3})/i.test(trimmed)
          ? `http://${trimmed}`
          : `https://${trimmed}`;

      try {
        const u = new URL(normalizedUrl);
        const host = u.hostname.replace(/^www\./i, '').toLowerCase();
        const ap = autoplay ? '1' : '0';

        // 1. YouTube & youtu.be -> real watch URL in native child WebView (or nocookie embed fallback)
        if (
          host === 'youtube.com' ||
          host === 'm.youtube.com' ||
          host === 'music.youtube.com' ||
          host === 'youtube-nocookie.com' ||
          host === 'youtu.be'
        ) {
          let videoId = '';
          let isShorts = false;
          const isMusicYt = host === 'music.youtube.com';
          let listId = u.searchParams.get('list') || '';
          const startSec =
            parseYouTubeStartSeconds(u.searchParams.get('t')) ||
            parseYouTubeStartSeconds(u.searchParams.get('start'));

          if (host === 'youtu.be') {
            videoId = u.pathname.split('/').filter(Boolean)[0] || '';
          } else if (u.pathname === '/watch') {
            videoId = u.searchParams.get('v') || '';
          } else if (u.pathname === '/results' && u.searchParams.get('search_query')) {
            if (nativeWebview) {
              return {
                kind: 'url',
                provider: 'youtube-site',
                raw: trimmed,
                label: `YouTube: ${u.searchParams.get('search_query').trim()}`,
                embedUrl: u.toString(),
                nativeUrl: u.toString(),
                externalUrl: u.toString(),
                isMediaEmbed: false
              };
            }
            const sq = u.searchParams.get('search_query').trim();
            return {
              kind: 'yt_search',
              raw: trimmed,
              query: sq,
              label: `YouTube: ${sq}`,
              embedUrl: '',
              nativeUrl: '',
              externalUrl: u.toString(),
              isMediaEmbed: false
            };
          } else {
            const segs = u.pathname.split('/').filter(Boolean);
            if (
              segs.length >= 2 &&
              ['embed', 'shorts', 'live', 'v'].includes(segs[0].toLowerCase())
            ) {
              isShorts = segs[0].toLowerCase() === 'shorts';
              videoId = segs[1];
            }
          }

          if (videoId && /^[A-Za-z0-9_-]{6,20}$/.test(videoId)) {
            const params = new URLSearchParams({
              autoplay: ap,
              playsinline: '1',
              rel: '0'
            });
            if (startSec > 0) params.set('start', String(startSec));
            if (listId) params.set('list', listId);

            let nativeWatchUrl;
            if (isMusicYt) {
              const mp = new URLSearchParams({ v: videoId });
              if (listId) mp.set('list', listId);
              nativeWatchUrl = `https://music.youtube.com/watch?${mp.toString()}`;
            } else if (isShorts) {
              nativeWatchUrl = `https://www.youtube.com/shorts/${encodeURIComponent(videoId)}`;
            } else {
              const wp = new URLSearchParams({ v: videoId });
              if (listId) wp.set('list', listId);
              if (startSec > 0) wp.set('t', `${startSec}s`);
              nativeWatchUrl = `https://www.youtube.com/watch?${wp.toString()}`;
            }

            return {
              kind: 'embed',
              provider: 'youtube',
              videoId,
              raw: trimmed,
              label: `YouTube · ${videoId}`,
              embedUrl: `https://www.youtube-nocookie.com/embed/${encodeURIComponent(videoId)}?${params.toString()}`,
              nativeUrl: nativeWatchUrl,
              externalUrl: nativeWatchUrl,
              isMediaEmbed: true
            };
          }

          if (listId && /^[A-Za-z0-9_-]{6,64}$/.test(listId)) {
            const params = new URLSearchParams({
              list: listId,
              autoplay: ap,
              playsinline: '1',
              rel: '0'
            });
            const playlistUrl = isMusicYt
              ? `https://music.youtube.com/playlist?list=${encodeURIComponent(listId)}`
              : `https://www.youtube.com/playlist?list=${encodeURIComponent(listId)}`;
            return {
              kind: 'embed',
              provider: 'youtube-playlist',
              raw: trimmed,
              label: `Playlist · ${listId.slice(0, 12)}`,
              embedUrl: `https://www.youtube-nocookie.com/embed/videoseries?${params.toString()}`,
              nativeUrl: playlistUrl,
              externalUrl: playlistUrl,
              isMediaEmbed: !nativeWebview
            };
          }

          if (u.pathname === '/' || u.pathname === '') {
            if (nativeWebview) {
              const siteUrl = isMusicYt ? 'https://music.youtube.com/' : 'https://www.youtube.com/';
              return {
                kind: 'url',
                provider: 'youtube-site',
                raw: siteUrl,
                label: isMusicYt ? 'YouTube Music' : 'YouTube',
                embedUrl: siteUrl,
                nativeUrl: siteUrl,
                externalUrl: siteUrl,
                isMediaEmbed: false
              };
            }
            return {
              kind: 'home',
              raw: '',
              label: 'YouTube',
              embedUrl: '',
              nativeUrl: '',
              externalUrl: 'https://www.youtube.com',
              isMediaEmbed: false
            };
          }
        }

        // 2. Twitch channel -> full-viewport Twitch player
        if (host === 'twitch.tv' || host === 'm.twitch.tv') {
          const segs = u.pathname.split('/').filter(Boolean);
          if (segs.length === 1 && /^[A-Za-z0-9_]{2,30}$/.test(segs[0])) {
            const parentHost = location.hostname || '127.0.0.1';
            return {
              kind: 'embed',
              provider: 'twitch',
              raw: trimmed,
              label: `Twitch · ${segs[0]}`,
              embedUrl: `https://player.twitch.tv/?channel=${encodeURIComponent(segs[0])}&parent=${encodeURIComponent(parentHost)}&autoplay=${autoplay ? 'true' : 'false'}`,
              nativeUrl: u.toString(),
              externalUrl: u.toString(),
              isMediaEmbed: true
            };
          }
        }

        // 3. Vimeo video -> full-viewport Vimeo player
        if (host === 'vimeo.com') {
          const segs = u.pathname.split('/').filter(Boolean);
          if (segs.length === 1 && /^\d+$/.test(segs[0])) {
            return {
              kind: 'embed',
              provider: 'vimeo',
              raw: trimmed,
              label: `Vimeo · ${segs[0]}`,
              embedUrl: `https://player.vimeo.com/video/${segs[0]}?autoplay=${ap}`,
              nativeUrl: `https://player.vimeo.com/video/${segs[0]}?autoplay=${ap}`,
              externalUrl: u.toString(),
              isMediaEmbed: true
            };
          }
        }

        // 4. Loom share -> full-viewport Loom embed
        if (host === 'loom.com') {
          const segs = u.pathname.split('/').filter(Boolean);
          if (segs.length >= 2 && segs[0] === 'share' && /^[A-Za-z0-9]+$/.test(segs[1])) {
            return {
              kind: 'embed',
              provider: 'loom',
              raw: trimmed,
              label: `Loom · ${segs[1].slice(0, 8)}`,
              embedUrl: `https://www.loom.com/embed/${segs[1]}`,
              nativeUrl: `https://www.loom.com/embed/${segs[1]}`,
              externalUrl: u.toString(),
              isMediaEmbed: true
            };
          }
        }

        return {
          kind: 'url',
          raw: u.toString(),
          label: u.host + (u.pathname && u.pathname !== '/' ? u.pathname : ''),
          embedUrl: u.toString(),
          nativeUrl: u.toString(),
          externalUrl: u.toString(),
          isMediaEmbed: false
        };
      } catch {}
    }

    // Otherwise treat free text as an instant YouTube search query
    return {
      kind: 'yt_search',
      raw: trimmed,
      query: trimmed,
      label: `YouTube: ${trimmed}`,
      embedUrl: '',
      nativeUrl: '',
      externalUrl: `https://www.youtube.com/results?search_query=${encodeURIComponent(trimmed)}`,
      isMediaEmbed: false
    };
  }

  const mbState = {
    enabled: (() => {
      const saved = localStorage.getItem('mdv-mini-browser');
      if (saved === '1') return true;
      if (saved === '0') return false;
      return Boolean(initCfg.defaultMiniBrowser);
    })(),
    minimized: false,
    fullscreen: false,
    docked: localStorage.getItem('mdv-mb-docked') === '1',
    dockHeight: (() => {
      const v = Number(localStorage.getItem('mdv-mb-dock-height') || '0');
      return Number.isFinite(v) && v >= 140 ? Math.round(v) : 0;
    })(),
    borderlessPref: localStorage.getItem('mdv-mb-borderless') || 'auto', // 'auto' | '1' | '0'
    width: (() => {
      try {
        const s = JSON.parse(localStorage.getItem('mdv-mb-size') || 'null');
        return Number.isFinite(s?.w) ? Math.max(260, Math.min(1200, s.w)) : 420;
      } catch {
        return 420;
      }
    })(),
    height: (() => {
      try {
        const s = JSON.parse(localStorage.getItem('mdv-mb-size') || 'null');
        return Number.isFinite(s?.h) ? Math.max(165, Math.min(900, s.h)) : 268;
      } catch {
        return 268;
      }
    })(),
    currentInput: localStorage.getItem('mdv-mb-last-input') || '',
    currentLabel: localStorage.getItem('mdv-mb-last-label') || 'Mini navegador',
    currentTarget: null,
    liveUrl: '',
    childOnMediaWatch: null,
    topbarPeek: false,
    ytQuery: '',
    ytLoading: false,
    ytResults: [],
    ytError: '',
    recents: (() => {
      try {
        const arr = JSON.parse(localStorage.getItem('mdv-mb-recents') || '[]');
        return Array.isArray(arr) ? arr.slice(0, 8) : [];
      } catch {
        return [];
      }
    })(),
    bootedFrameOnce: false,
    lastBoundsMsg: ''
  };

  const hasNativeMiniWebview = Boolean(
    window.__MDV_NATIVE_MINI_WEBVIEW__ || window.__MDV_NATIVE_WIN__ || window.__MDV_NATIVE_MAC__
  );
  let mbPeekHideTimer = 0;

  function isYouTubeWatchLikeUrl(rawUrl) {
    try {
      const u = new URL(String(rawUrl || ''));
      const h = u.hostname.replace(/^www\./i, '').toLowerCase();
      if (h !== 'youtube.com' && h !== 'm.youtube.com') return false;
      return (
        u.pathname === '/watch' ||
        u.pathname.startsWith('/live/') ||
        u.pathname.startsWith('/shorts/')
      );
    } catch {
      return false;
    }
  }

  function isMiniBrowserEffectivelyDocked() {
    return Boolean(
      mbState.enabled &&
        mbState.docked &&
        !mbState.minimized &&
        !mbState.fullscreen &&
        sideZoneEl &&
        mbSideDockSlotEl &&
        !document.body.classList.contains('hide-side-zone')
    );
  }

  function isMiniBrowserEffectivelyBorderless() {
    const isEmbedOrFrame = Boolean(
      mbState.currentTarget &&
        (mbState.currentTarget.kind === 'embed' || mbState.currentTarget.kind === 'url')
    );
    if (!isEmbedOrFrame) return false;
    if (mbState.borderlessPref === '1') return true;
    if (mbState.borderlessPref === '0') return false;
    if (typeof mbState.childOnMediaWatch === 'boolean') {
      return mbState.childOnMediaWatch;
    }
    return Boolean(mbState.currentTarget?.isMediaEmbed);
  }

  function rectsIntersect(a, b) {
    if (!a || !b || a.width <= 0 || a.height <= 0 || b.width <= 0 || b.height <= 0) return false;
    return !(a.right <= b.left || a.left >= b.right || a.bottom <= b.top || a.top >= b.bottom);
  }

  function isMiniBrowserOccludedByOverlay(stageRect) {
    if (modalEl && !modalEl.hidden) return true;
    if (
      settingsPopoverEl &&
      !settingsPopoverEl.hidden &&
      rectsIntersect(settingsPopoverEl.getBoundingClientRect(), stageRect)
    ) {
      return true;
    }
    const openPairs = [
      [homeWrapEl, homePopoverEl],
      [termWslWrapEl, termWslPopoverEl],
      [termIbxWrapEl, termIbxPopoverEl],
      [termMoreWrapEl, termMorePopoverEl]
    ];
    for (let i = 0; i < openPairs.length; i++) {
      const wrap = openPairs[i][0];
      const pop = openPairs[i][1];
      if (
        wrap?.classList.contains('is-open') &&
        pop &&
        !pop.hidden &&
        rectsIntersect(pop.getBoundingClientRect(), stageRect)
      ) {
        return true;
      }
    }
    if (
      activeOpenCombobox?.popover &&
      !activeOpenCombobox.popover.hidden &&
      rectsIntersect(activeOpenCombobox.popover.getBoundingClientRect(), stageRect)
    ) {
      return true;
    }
    return false;
  }

  let mbBoundsSyncRaf = 0;
  function scheduleSyncNativeMiniBrowserBounds() {
    if (!hasNativeMiniWebview || mbBoundsSyncRaf) return;
    mbBoundsSyncRaf = requestAnimationFrame(() => {
      mbBoundsSyncRaf = 0;
      syncNativeMiniBrowserBounds({ force: false });
    });
  }

  function syncNativeMiniBrowserBounds({ force = false } = {}) {
    if (!hasNativeMiniWebview) return;
    if (force && mbBoundsSyncRaf) {
      cancelAnimationFrame(mbBoundsSyncRaf);
      mbBoundsSyncRaf = 0;
    }
    const hasActiveWebPage = Boolean(
      mbState.enabled &&
        mbState.currentTarget &&
        (mbState.currentTarget.kind === 'embed' || mbState.currentTarget.kind === 'url')
    );
    const vpW = Math.max(1, Math.round(window.innerWidth || 1440));
    const vpH = Math.max(1, Math.round(window.innerHeight || 900));

    if (!hasActiveWebPage || !miniBrowserEl) {
      const msg = `mb:bounds:0,0,0,0,0,0,${vpW},${vpH}`;
      if (force || msg !== mbState.lastBoundsMsg) {
        mbState.lastBoundsMsg = msg;
        postNativeWin(msg);
      }
      return;
    }

    if (mbState.minimized) {
      const msg = `mb:bounds:1,1,0,0,1,1,${vpW},${vpH}`;
      if (force || msg !== mbState.lastBoundsMsg) {
        mbState.lastBoundsMsg = msg;
        postNativeWin(msg);
      }
      return;
    }

    const stageNode = mbStageEl || miniBrowserEl;
    const r = stageNode.getBoundingClientRect();
    if (isMiniBrowserOccludedByOverlay(r)) {
      const msg = `mb:bounds:1,1,0,0,1,1,${vpW},${vpH}`;
      if (force || msg !== mbState.lastBoundsMsg) {
        mbState.lastBoundsMsg = msg;
        postNativeWin(msg);
      }
      return;
    }

    const borderless = isMiniBrowserEffectivelyBorderless();
    const topbarShown =
      !borderless ||
      mbState.topbarPeek ||
      Boolean(miniBrowserEl.matches(':focus-within'));

    let x = r.left;
    let y = r.top;
    let w = r.width;
    let h = r.height;

    if (borderless && topbarShown) {
      // In borderless mode `.mdv-mb-topbar` is `position: absolute` (no flex reflow on hover peek),
      // so leave the top 31px uncovered while the topbar is peeking or focused.
      y += 31;
      h -= 31;
    }

    if (!mbState.fullscreen) {
      if (isMiniBrowserEffectivelyDocked()) {
        x += 1;
        w -= 1;
        if (!topbarShown) {
          y += 6;
          h -= 6;
        }
      } else {
        // Keep outer 5px top/left resize & hover strips in the main UI uncovered by the native child HWND/NSView
        x += 4;
        w -= 5;
        h -= 1;
        if (!topbarShown) {
          y += 5;
          h -= 5;
        }
      }
    }

    const rx = Math.max(0, Math.round(x));
    const ry = Math.max(0, Math.round(y));
    const rw = Math.max(1, Math.round(w));
    const rh = Math.max(1, Math.round(h));
    const msg = `mb:bounds:1,0,${rx},${ry},${rw},${rh},${vpW},${vpH}`;
    if (force || msg !== mbState.lastBoundsMsg) {
      mbState.lastBoundsMsg = msg;
      postNativeWin(msg);
    }
  }

  window.__mdvSyncNativeMiniBounds = () => {
    syncNativeMiniBrowserBounds({ force: true });
  };

  function revealMiniBrowserTopbarPeek(durationMs = 1900) {
    if (!mbState.enabled || !isMiniBrowserEffectivelyBorderless()) return;
    clearTimeout(mbPeekHideTimer);
    if (!mbState.topbarPeek) {
      mbState.topbarPeek = true;
      miniBrowserEl?.classList.add('is-topbar-peek');
      syncNativeMiniBrowserBounds();
    }
    mbPeekHideTimer = setTimeout(() => {
      if (
        mbTopbarEl?.matches(':hover') ||
        miniBrowserEl?.matches(':focus-within')
      ) {
        revealMiniBrowserTopbarPeek(1500);
        return;
      }
      mbState.topbarPeek = false;
      miniBrowserEl?.classList.remove('is-topbar-peek');
      syncNativeMiniBrowserBounds();
    }, durationMs);
  }

  window.__mdvOnMiniChildTopHover = () => {
    revealMiniBrowserTopbarPeek(2000);
  };

  window.__mdvOnMiniChildFullscreen = (on) => {
    if (!mbState.enabled) return;
    setMiniBrowserFullscreen(Boolean(on));
  };

  window.__mdvOnMiniChildEscape = () => {
    if (mbState.enabled && mbState.fullscreen) {
      setMiniBrowserFullscreen(false);
    }
  };

  window.__mdvOnMiniChildMeta = (meta) => {
    if (!meta || typeof meta !== 'object') return;
    if (typeof meta.url === 'string' && meta.url && meta.url !== 'about:blank') {
      mbState.liveUrl = meta.url;
      mbState.currentInput = meta.url;
      if (mbInputEl && document.activeElement !== mbInputEl) {
        mbInputEl.value = meta.url;
      }
      const prevWatch = mbState.childOnMediaWatch;
      mbState.childOnMediaWatch = isYouTubeWatchLikeUrl(meta.url);
      try {
        localStorage.setItem('mdv-mb-last-input', meta.url);
      } catch {}
      if (prevWatch !== mbState.childOnMediaWatch) {
        syncMiniBrowserUi();
      }
    }
    if (typeof meta.title === 'string' && meta.title.trim()) {
      const cleanTitle =
        meta.title.replace(/\s*-\s*YouTube$/i, '').trim() || meta.title.trim();
      mbState.currentLabel = cleanTitle;
      if (mbRestoreLabelEl) {
        mbRestoreLabelEl.textContent = cleanTitle;
      }
      try {
        localStorage.setItem('mdv-mb-last-label', cleanTitle);
      } catch {}
      if (mbState.liveUrl || mbState.currentInput) {
        recordMiniBrowserRecent(mbState.liveUrl || mbState.currentInput, cleanTitle);
      }
    }
  };

  function applyMiniBrowserGeometry() {
    if (!miniBrowserEl) return;
    const docked = isMiniBrowserEffectivelyDocked();
    if (document.body.classList.contains('has-docked-mini-browser') !== docked) {
      document.body.classList.toggle('has-docked-mini-browser', docked);
    }
    if (miniBrowserEl.classList.contains('is-docked') !== docked) {
      miniBrowserEl.classList.toggle('is-docked', docked);
    }

    if (docked && sideZoneEl && mbSideDockSlotEl) {
      const sideRect = sideZoneEl.getBoundingClientRect();
      const sideW = Math.max(260, Math.round(sideRect.width));
      const sideH = Math.max(320, Math.round(sideRect.height));
      document.documentElement.style.setProperty('--mdv-active-side-px', `${sideW}px`);

      const topBarOffset = isMiniBrowserEffectivelyBorderless() ? 0 : 31;
      const defaultDockH = Math.round((sideW * 9) / 16) + topBarOffset;
      const minDockH = 150;
      const maxDockH = Math.max(minDockH, sideH - 180);
      const rawH = mbState.dockHeight > 0 ? mbState.dockHeight : defaultDockH;
      const dockH = Math.max(minDockH, Math.min(maxDockH, Math.round(rawH)));

      if (mbSideDockSlotEl.hidden) mbSideDockSlotEl.hidden = false;
      mbSideDockSlotEl.style.height = `${dockH}px`;
      mbSideDockSlotEl.style.flexBasis = `${dockH}px`;

      const slotRect = mbSideDockSlotEl.getBoundingClientRect();
      miniBrowserEl.style.left = `${Math.round(slotRect.left)}px`;
      miniBrowserEl.style.top = `${Math.round(slotRect.top)}px`;
      miniBrowserEl.style.right = 'auto';
      miniBrowserEl.style.bottom = 'auto';
      miniBrowserEl.style.width = `${Math.max(240, Math.round(slotRect.width))}px`;
      miniBrowserEl.style.height = `${Math.max(140, Math.round(slotRect.height))}px`;
      syncNativeMiniBrowserBounds();
      return;
    }

    if (mbSideDockSlotEl && !mbSideDockSlotEl.hidden) {
      mbSideDockSlotEl.hidden = true;
    }
    miniBrowserEl.style.left = '';
    miniBrowserEl.style.top = '';
    miniBrowserEl.style.right = '';
    miniBrowserEl.style.bottom = '';

    const maxW = Math.max(280, window.innerWidth - 32);
    const maxH = Math.max(180, window.innerHeight - 86);
    const w = Math.max(260, Math.min(maxW, Math.round(mbState.width)));
    const h = Math.max(160, Math.min(maxH, Math.round(mbState.height)));
    miniBrowserEl.style.width = `${w}px`;
    miniBrowserEl.style.height = `${h}px`;
    syncNativeMiniBrowserBounds();
  }

  function recordMiniBrowserRecent(inputStr, labelStr) {
    const cleanInput = String(inputStr || '').trim();
    if (!cleanInput) return;
    const label = String(labelStr || cleanInput).trim();
    mbState.recents = [
      { input: cleanInput, label },
      ...mbState.recents.filter((r) => r?.input !== cleanInput)
    ].slice(0, 6);
    try {
      localStorage.setItem('mdv-mb-recents', JSON.stringify(mbState.recents));
    } catch {}
  }

  function renderMiniBrowserHomeDom() {
    if (!mbHomeViewEl) return;
    const parts = [];
    if (mbState.ytLoading) {
      parts.push(
        `<div class="mdv-mb-home-hint">Buscando <strong>${escapeHtmlText(mbState.ytQuery)}</strong> en YouTube...</div>`
      );
    } else if (mbState.ytQuery) {
      if (mbState.ytResults.length > 0) {
        parts.push(
          `<div class="mdv-mb-home-section-title">Resultados en YouTube · ${escapeHtmlText(mbState.ytQuery)}</div>`
        );
        parts.push(`<div class="mdv-mb-yt-grid">`);
        for (const item of mbState.ytResults) {
          const sub = [item.channel, item.views].filter(Boolean).join(' · ');
          parts.push(`
            <button type="button" class="mdv-mb-yt-card" data-mb-play-vid="${escapeHtmlAttr(item.videoId)}" data-mb-vid-title="${escapeHtmlAttr(item.title)}">
              <div class="mdv-mb-yt-thumb-wrap">
                <img class="mdv-mb-yt-thumb" src="${escapeHtmlAttr(item.thumbnail)}" alt="" loading="lazy" />
                <span class="mdv-mb-yt-dur">${escapeHtmlText(item.duration || '')}</span>
              </div>
              <div class="mdv-mb-yt-info">
                <div class="mdv-mb-yt-title">${escapeHtmlText(item.title)}</div>
                ${sub ? `<div class="mdv-mb-yt-meta">${escapeHtmlText(sub)}</div>` : ''}
              </div>
            </button>`);
        }
        parts.push(`</div>`);
      } else {
        const ytExt = `https://www.youtube.com/results?search_query=${encodeURIComponent(mbState.ytQuery)}`;
        parts.push(`
          <div class="mdv-mb-home-hint">${escapeHtmlText(mbState.ytError || 'Sin resultados directos. Puedes abrir la búsqueda en el navegador o pegar el enlace del video arriba.')}</div>
          <div><button type="button" class="mdv-pane-btn" data-mb-ext-url="${escapeHtmlAttr(ytExt)}">Abrir búsqueda en YouTube ↗</button></div>`);
      }
    } else {
      parts.push(
        `<div class="mdv-mb-home-hint">Escribe arriba para <strong>buscar videos en YouTube</strong> (se reproducen al 100% sin bordes) o pega cualquier URL (<code>youtu.be/...</code>, <code>localhost:3000</code>, documentación, etc.).</div>`
      );
      if (hasNativeMiniWebview) {
        parts.push(`
          <div class="mdv-mb-quick-actions">
            <button type="button" class="mdv-mb-quick-btn" data-mb-open-recent="https://www.youtube.com" data-mb-recent-label="YouTube">▶ Abrir YouTube.com</button>
            <button type="button" class="mdv-mb-quick-btn" data-mb-open-recent="https://music.youtube.com" data-mb-recent-label="YouTube Music">♫ YouTube Music</button>
          </div>`);
      }
    }

    if (mbState.recents.length > 0 && !mbState.ytLoading) {
      parts.push(`<div class="mdv-mb-home-section-title">Recientes</div>`);
      for (const rec of mbState.recents) {
        if (!rec?.input) continue;
        parts.push(`
          <div class="mdv-mb-recent-row">
            <button type="button" class="mdv-mb-recent-btn" data-mb-open-recent="${escapeHtmlAttr(rec.input)}" data-mb-recent-label="${escapeHtmlAttr(rec.label || rec.input)}" title="${escapeHtmlAttr(rec.input)}">${escapeHtmlText(rec.label || rec.input)}</button>
            <button type="button" class="mdv-mb-recent-del" data-mb-del-recent="${escapeHtmlAttr(rec.input)}" title="Quitar de recientes">✕</button>
          </div>`);
      }
    }

    mbHomeViewEl.innerHTML = parts.join('');
  }

  function syncMiniBrowserUi() {
    const enabled = mbState.enabled;
    if (btnToggleMiniBrowser) {
      btnToggleMiniBrowser.setAttribute('aria-checked', enabled ? 'true' : 'false');
    }
    if (miniBrowserPillEl) {
      miniBrowserPillEl.textContent = enabled ? 'On' : 'Off';
      miniBrowserPillEl.classList.toggle('is-on', enabled);
    }
    if (!miniBrowserEl) return;

    if (!enabled) {
      miniBrowserEl.hidden = true;
      miniBrowserEl.classList.remove(
        'is-minimized',
        'is-fullscreen',
        'is-borderless',
        'is-topbar-peek',
        'is-docked'
      );
      document.body.classList.remove('has-docked-mini-browser');
      if (mbSideDockSlotEl) mbSideDockSlotEl.hidden = true;
      mbState.topbarPeek = false;
      if (mbRestorePillBtn) mbRestorePillBtn.hidden = true;
      if (mbFrameEl && mbFrameEl.getAttribute('src')) {
        mbFrameEl.setAttribute('src', 'about:blank');
      }
      if (hasNativeMiniWebview) {
        mbState.lastBoundsMsg = '';
        postNativeWin('mb:close');
      }
      mbState.bootedFrameOnce = false;
      return;
    }

    miniBrowserEl.hidden = false;
    const borderless = isMiniBrowserEffectivelyBorderless();
    if (!borderless && mbState.topbarPeek) {
      mbState.topbarPeek = false;
    }
    miniBrowserEl.classList.toggle('is-minimized', mbState.minimized);
    miniBrowserEl.classList.toggle('is-fullscreen', mbState.fullscreen && !mbState.minimized);
    miniBrowserEl.classList.toggle('is-borderless', borderless);
    miniBrowserEl.classList.toggle('is-topbar-peek', borderless && mbState.topbarPeek);
    applyMiniBrowserGeometry();

    if (mbBorderlessBtn) {
      mbBorderlessBtn.classList.toggle('is-active', borderless);
    }
    if (mbDockBtn) {
      mbDockBtn.classList.toggle('is-active', Boolean(mbState.docked));
      mbDockBtn.title = mbState.docked
        ? 'Desanclar de la barra lateral (volver a modo flotante)'
        : 'Anclar abajo en la barra lateral (Clickup, Calendar, Mail y GitHub quedan arriba)';
    }
    if (mbFullBtn) {
      mbFullBtn.classList.toggle('is-active', mbState.fullscreen);
      mbFullBtn.textContent = mbState.fullscreen ? '❐' : '⤢';
    }
    if (mbRestorePillBtn) {
      mbRestorePillBtn.hidden = !mbState.minimized;
    }
    if (mbRestoreLabelEl) {
      mbRestoreLabelEl.textContent = mbState.currentLabel || 'Mini navegador';
    }
    requestAnimationFrame(() => syncNativeMiniBrowserBounds());
  }

  async function runMiniBrowserYtSearch(query) {
    const cleanQ = String(query || '').trim();
    if (!cleanQ) return;
    mbState.ytQuery = cleanQ;
    mbState.ytLoading = true;
    mbState.ytError = '';
    mbState.currentTarget = {
      kind: 'yt_search',
      query: cleanQ,
      externalUrl: `https://www.youtube.com/results?search_query=${encodeURIComponent(cleanQ)}`,
      isMediaEmbed: false
    };
    if (mbFrameEl) {
      mbFrameEl.hidden = true;
      mbFrameEl.setAttribute('src', 'about:blank');
    }
    if (mbHomeViewEl) mbHomeViewEl.hidden = false;
    syncMiniBrowserUi();
    renderMiniBrowserHomeDom();

    try {
      const res = await fetch(`/api/mini-browser/yt-search?q=${encodeURIComponent(cleanQ)}`, {
        cache: 'no-store'
      });
      const data = await res.json().catch(() => ({}));
      mbState.ytResults = Array.isArray(data?.results) ? data.results : [];
      if (!res.ok || data?.ok === false) {
        mbState.ytError = data?.error || 'No se pudo buscar en YouTube.';
      }
    } catch {
      mbState.ytResults = [];
      mbState.ytError = 'Error de red al consultar YouTube.';
    } finally {
      mbState.ytLoading = false;
      renderMiniBrowserHomeDom();
    }
  }

  function navigateMiniBrowser(rawInput, { autoplay = true, customLabel = '' } = {}) {
    const target = resolveMiniBrowserTarget(rawInput, {
      autoplay,
      nativeWebview: hasNativeMiniWebview
    });
    mbState.currentTarget = target;
    mbState.currentInput = String(rawInput || '').trim();
    mbState.liveUrl = '';
    mbState.childOnMediaWatch = null;
    if (mbInputEl && document.activeElement !== mbInputEl) {
      mbInputEl.value = mbState.currentInput;
    }

    if (target.kind === 'home') {
      mbState.ytQuery = '';
      mbState.ytResults = [];
      mbState.ytLoading = false;
      mbState.currentLabel = 'Mini navegador';
      if (mbFrameEl) {
        mbFrameEl.hidden = true;
        mbFrameEl.setAttribute('src', 'about:blank');
      }
      if (mbHomeViewEl) mbHomeViewEl.hidden = false;
      renderMiniBrowserHomeDom();
      syncMiniBrowserUi();
      return;
    }

    if (target.kind === 'yt_search') {
      mbState.currentLabel = customLabel || target.label || 'YouTube';
      runMiniBrowserYtSearch(target.query);
      return;
    }

    mbState.currentLabel = customLabel || target.label || 'Mini navegador';
    mbState.liveUrl = target.nativeUrl || target.externalUrl || target.embedUrl || '';
    mbState.childOnMediaWatch = isYouTubeWatchLikeUrl(mbState.liveUrl)
      ? true
      : target.provider === 'youtube-site'
        ? false
        : null;
    try {
      localStorage.setItem('mdv-mb-last-input', mbState.currentInput);
      localStorage.setItem('mdv-mb-last-label', mbState.currentLabel);
    } catch {}
    recordMiniBrowserRecent(mbState.currentInput, mbState.currentLabel);

    if (mbHomeViewEl) mbHomeViewEl.hidden = true;
    mbState.bootedFrameOnce = true;

    if (hasNativeMiniWebview) {
      if (mbFrameEl) {
        mbFrameEl.hidden = true;
        if (mbFrameEl.getAttribute('src')) mbFrameEl.setAttribute('src', 'about:blank');
      }
      syncMiniBrowserUi();
      syncNativeMiniBrowserBounds({ force: true });
      const cinemaOn = mbState.borderlessPref !== '0';
      const navUrl = target.nativeUrl || target.embedUrl;
      if (navUrl) {
        postNativeWin(`mb:nav:${cinemaOn ? '1' : '0'}:${navUrl}`);
      }
      return;
    }

    if (mbFrameEl) {
      mbFrameEl.hidden = false;
      if (mbFrameEl.getAttribute('src') !== target.embedUrl) {
        mbFrameEl.setAttribute('src', target.embedUrl);
      }
    }
    syncMiniBrowserUi();
  }

  function setMiniBrowserFullscreen(nextFs) {
    const want = Boolean(nextFs);
    if (mbState.fullscreen === want) return;
    mbState.fullscreen = want;
    if (!want && document.fullscreenElement) {
      document.exitFullscreen?.().catch?.(() => {});
    }
    postNativeWin(want ? 'fullscreen:1' : 'fullscreen:0');
    syncMiniBrowserUi();
  }

  function setMiniBrowserEnabled(nextEnabled, { announce = true } = {}) {
    mbState.enabled = Boolean(nextEnabled);
    if (!mbState.enabled && mbState.fullscreen) {
      setMiniBrowserFullscreen(false);
    }
    mbState.minimized = false;
    localStorage.setItem('mdv-mini-browser', mbState.enabled ? '1' : '0');
    if (mbState.enabled && !mbState.bootedFrameOnce) {
      if (mbState.currentInput) {
        navigateMiniBrowser(mbState.currentInput, {
          autoplay: false,
          customLabel: mbState.currentLabel
        });
      } else {
        navigateMiniBrowser('', { autoplay: false });
      }
    } else {
      syncMiniBrowserUi();
    }
    if (announce) {
      savePrefs({ mini_browser: mbState.enabled });
      showToast(
        mbState.enabled
          ? 'Mini navegador activado'
          : 'Mini navegador cerrado (actívalo en ⚙)'
      );
    }
  }

  document.addEventListener('fullscreenchange', () => {
    const hasDomFs = Boolean(document.fullscreenElement);
    postNativeWin(hasDomFs || mbState.fullscreen ? 'fullscreen:1' : 'fullscreen:0');
  });

  btnToggleMiniBrowser?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    setMiniBrowserEnabled(!mbState.enabled, { announce: true });
  });

  mbFormEl?.addEventListener('submit', (e) => {
    e.preventDefault();
    const val = (mbInputEl?.value || '').trim();
    navigateMiniBrowser(val, { autoplay: true });
    mbInputEl?.blur();
  });

  mbHomeBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (mbInputEl) mbInputEl.value = '';
    navigateMiniBrowser('', { autoplay: false });
    requestAnimationFrame(() => mbInputEl?.focus());
  });

  mbBackBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (hasNativeMiniWebview) {
      postNativeWin('mb:back');
    }
  });

  mbFwdBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (hasNativeMiniWebview) {
      postNativeWin('mb:forward');
    }
  });

  mbHoverStripEl?.addEventListener('mouseenter', () => {
    revealMiniBrowserTopbarPeek(2000);
  });

  mbTopbarEl?.addEventListener('mouseleave', () => {
    if (mbState.topbarPeek && !miniBrowserEl?.matches(':focus-within')) {
      clearTimeout(mbPeekHideTimer);
      mbPeekHideTimer = setTimeout(() => {
        if (!mbTopbarEl?.matches(':hover') && !miniBrowserEl?.matches(':focus-within')) {
          mbState.topbarPeek = false;
          miniBrowserEl?.classList.remove('is-topbar-peek');
          syncNativeMiniBrowserBounds();
        }
      }, 380);
    }
  });

  mbInputEl?.addEventListener('focus', () => {
    syncNativeMiniBrowserBounds();
  });

  mbInputEl?.addEventListener('blur', () => {
    setTimeout(() => syncNativeMiniBrowserBounds(), 60);
  });

  mbBorderlessBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    const next = !isMiniBrowserEffectivelyBorderless();
    mbState.borderlessPref = next ? '1' : '0';
    if (!next) {
      mbState.topbarPeek = false;
    }
    localStorage.setItem('mdv-mb-borderless', mbState.borderlessPref);
    if (hasNativeMiniWebview) {
      postNativeWin(`mb:cinema:${next ? '1' : '0'}`);
    }
    syncMiniBrowserUi();
    showToast(next ? 'Mini navegador: modo cine sin bordes' : 'Mini navegador: vista completa con barra fija');
  });

  mbDockBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    mbState.docked = !mbState.docked;
    try {
      localStorage.setItem('mdv-mb-docked', mbState.docked ? '1' : '0');
    } catch {}
    if (mbState.docked) {
      if (mbState.fullscreen) setMiniBrowserFullscreen(false);
      if (document.body.classList.contains('hide-side-zone')) {
        toggleSideZone(false);
      }
    }
    syncMiniBrowserUi();
    showToast(
      mbState.docked
        ? 'Mini navegador anclado a la barra lateral'
        : 'Mini navegador en modo flotante'
    );
  });

  mbReloadBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (mbState.currentTarget?.kind === 'yt_search') {
      runMiniBrowserYtSearch(mbState.currentTarget.query);
    } else if (hasNativeMiniWebview) {
      postNativeWin('mb:reload');
    } else if (mbState.currentTarget?.embedUrl && mbFrameEl) {
      const url = mbState.currentTarget.embedUrl;
      mbFrameEl.setAttribute('src', 'about:blank');
      requestAnimationFrame(() => mbFrameEl.setAttribute('src', url));
    }
  });

  mbExtBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    const ext =
      mbState.liveUrl || mbState.currentTarget?.externalUrl || 'https://www.youtube.com';
    openExternalUrl(ext);
  });

  mbFullBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    setMiniBrowserFullscreen(!mbState.fullscreen);
  });

  mbMinBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (mbState.fullscreen) setMiniBrowserFullscreen(false);
    mbState.minimized = true;
    syncMiniBrowserUi();
    if (hasNativeMiniWebview) {
      postNativeWin('mb:focus_main');
    }
    if (focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  });

  mbRestorePillBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    mbState.minimized = false;
    syncMiniBrowserUi();
  });

  mbCloseBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    setMiniBrowserEnabled(false, { announce: true });
    if (focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  });

  mbHomeViewEl?.addEventListener('click', (e) => {
    const vidBtn = e.target.closest('[data-mb-play-vid]');
    if (vidBtn) {
      const vid = vidBtn.getAttribute('data-mb-play-vid');
      const vTitle = vidBtn.getAttribute('data-mb-vid-title') || '';
      if (vid) {
        const ytUrl = `https://youtu.be/${vid}`;
        if (mbInputEl) mbInputEl.value = ytUrl;
        navigateMiniBrowser(ytUrl, { autoplay: true, customLabel: vTitle || `YouTube · ${vid}` });
      }
      return;
    }
    const recBtn = e.target.closest('[data-mb-open-recent]');
    if (recBtn) {
      const inp = recBtn.getAttribute('data-mb-open-recent') || '';
      const lbl = recBtn.getAttribute('data-mb-recent-label') || '';
      if (mbInputEl) mbInputEl.value = inp;
      navigateMiniBrowser(inp, { autoplay: true, customLabel: lbl });
      return;
    }
    const delBtn = e.target.closest('[data-mb-del-recent]');
    if (delBtn) {
      e.stopPropagation();
      const inp = delBtn.getAttribute('data-mb-del-recent') || '';
      mbState.recents = mbState.recents.filter((r) => r?.input !== inp);
      try {
        localStorage.setItem('mdv-mb-recents', JSON.stringify(mbState.recents));
      } catch {}
      renderMiniBrowserHomeDom();
      return;
    }
    const extBtn = e.target.closest('[data-mb-ext-url]');
    if (extBtn) {
      const u = extBtn.getAttribute('data-mb-ext-url');
      if (u) openExternalUrl(u);
    }
  });

  miniBrowserEl?.querySelectorAll('[data-mb-resize]').forEach((handleEl) => {
    handleEl.addEventListener('dblclick', (e) => {
      e.preventDefault();
      e.stopPropagation();
      const topBarOffset = isMiniBrowserEffectivelyBorderless() ? 0 : 31;
      if (isMiniBrowserEffectivelyDocked()) {
        const sideW = sideZoneEl?.getBoundingClientRect().width || mbState.width;
        mbState.dockHeight = Math.round((sideW * 9) / 16) + topBarOffset;
        applyMiniBrowserGeometry();
        try {
          localStorage.setItem('mdv-mb-dock-height', String(Math.round(mbState.dockHeight)));
        } catch {}
        showToast('Mini navegador: altura 16:9 en barra lateral');
        return;
      }
      mbState.height = Math.round((mbState.width * 9) / 16) + topBarOffset;
      applyMiniBrowserGeometry();
      try {
        localStorage.setItem(
          'mdv-mb-size',
          JSON.stringify({ w: Math.round(mbState.width), h: Math.round(mbState.height) })
        );
      } catch {}
      showToast('Mini navegador: proporción 16:9');
    });

    handleEl.addEventListener('pointerdown', (e) => {
      if (e.button !== 0 || mbState.fullscreen) return;
      e.preventDefault();
      e.stopPropagation();
      const mode = handleEl.getAttribute('data-mb-resize') || 'nw';
      const resizingDocked = isMiniBrowserEffectivelyDocked();
      if (resizingDocked && mode !== 'n') return;
      const startX = e.clientX;
      const startY = e.clientY;
      const rect = miniBrowserEl.getBoundingClientRect();
      const startW = rect.width;
      const startH = rect.height;
      const pid = e.pointerId;
      try {
        handleEl.setPointerCapture?.(pid);
      } catch {}
      miniBrowserEl.classList.add('is-resizing');

      let mbDragRaf = 0;
      let mbDragFinished = false;
      const onMove = (mv) => {
        const cx = mv.clientX;
        const cy = mv.clientY;
        if (mbDragRaf) return;
        mbDragRaf = requestAnimationFrame(() => {
          mbDragRaf = 0;
          if (resizingDocked) {
            const sideH = Math.max(320, sideZoneEl?.getBoundingClientRect().height || window.innerHeight);
            const maxDockH = Math.max(150, sideH - 180);
            mbState.dockHeight = Math.max(
              150,
              Math.min(maxDockH, Math.round(startH + (startY - cy)))
            );
            applyMiniBrowserGeometry();
            return;
          }
          const maxW = Math.max(280, window.innerWidth - 32);
          const maxH = Math.max(180, window.innerHeight - 86);
          if (mode === 'nw' || mode === 'w') {
            mbState.width = Math.max(260, Math.min(maxW, startW + (startX - cx)));
          }
          if (mode === 'nw' || mode === 'n') {
            mbState.height = Math.max(160, Math.min(maxH, startH + (startY - cy)));
          }
          applyMiniBrowserGeometry();
        });
      };

      const onUp = () => {
        if (mbDragFinished) return;
        mbDragFinished = true;
        if (mbDragRaf) cancelAnimationFrame(mbDragRaf);
        try {
          handleEl.releasePointerCapture?.(pid);
        } catch {}
        miniBrowserEl.classList.remove('is-resizing');
        window.removeEventListener('pointermove', onMove, true);
        window.removeEventListener('pointerup', onUp, true);
        window.removeEventListener('pointercancel', onUp, true);
        handleEl.removeEventListener('lostpointercapture', onUp);
        try {
          if (resizingDocked) {
            localStorage.setItem('mdv-mb-dock-height', String(Math.round(mbState.dockHeight)));
          } else {
            localStorage.setItem(
              'mdv-mb-size',
              JSON.stringify({ w: Math.round(mbState.width), h: Math.round(mbState.height) })
            );
          }
        } catch {}
      };

      window.addEventListener('pointermove', onMove, true);
      window.addEventListener('pointerup', onUp, true);
      window.addEventListener('pointercancel', onUp, true);
      handleEl.addEventListener('lostpointercapture', onUp);
    });
  });

  window.addEventListener('resize', () => {
    if (mbState.enabled) {
      if (!mbState.fullscreen && !mbState.minimized) {
        applyMiniBrowserGeometry();
      } else {
        syncNativeMiniBrowserBounds();
      }
    }
  });

  try {
    if (typeof ResizeObserver !== 'undefined' && sideZoneEl) {
      let lastSideW = 0;
      let lastSideH = 0;
      const sideDockRo = new ResizeObserver((entries) => {
        const cr = entries?.[0]?.contentRect;
        const nw = cr ? Math.round(cr.width) : 0;
        const nh = cr ? Math.round(cr.height) : 0;
        if (nw === lastSideW && nh === lastSideH) return;
        lastSideW = nw;
        lastSideH = nh;
        if (mbState.enabled && mbState.docked && !mbState.fullscreen && !mbState.minimized) {
          applyMiniBrowserGeometry();
        }
      });
      sideDockRo.observe(sideZoneEl);
    }

    if (typeof MutationObserver !== 'undefined' && document.body) {
      let lastSideHidden = document.body.classList.contains('hide-side-zone');
      const bodySideClassObserver = new MutationObserver(() => {
        const nowHidden = document.body.classList.contains('hide-side-zone');
        if (nowHidden === lastSideHidden) return;
        lastSideHidden = nowHidden;
        if (mbState.enabled && mbState.docked) {
          applyMiniBrowserGeometry();
        }
      });
      bodySideClassObserver.observe(document.body, {
        attributes: true,
        attributeFilter: ['class']
      });
    }

    if (hasNativeMiniWebview && typeof MutationObserver !== 'undefined') {
      const overlayObserver = new MutationObserver(() => {
        if (mbState.enabled) scheduleSyncNativeMiniBrowserBounds();
      });
      const watchedOverlays = [
        modalEl,
        settingsPopoverEl,
        homePopoverEl,
        termWslPopoverEl,
        termIbxPopoverEl,
        termMorePopoverEl
      ];
      for (const ov of watchedOverlays) {
        if (ov) {
          overlayObserver.observe(ov, { attributes: true, attributeFilter: ['hidden'] });
        }
      }
    }
  } catch {}

  document.addEventListener(
    'keydown',
    (e) => {
      if (e.key === 'Escape' && mbState.enabled && mbState.fullscreen) {
        e.preventDefault();
        e.stopPropagation();
        setMiniBrowserFullscreen(false);
      }
    },
    true
  );
  let savedTreeFragment = null;
  let treeSearchTimer = null;
  let treeSearchAbort = null;
  let treeSearchActive = false;

  function resetTreeSearchSnapshot() {
    clearTimeout(treeSearchTimer);
    treeSearchTimer = null;
    if (treeSearchAbort) {
      try { treeSearchAbort.abort(); } catch {}
      treeSearchAbort = null;
    }
    savedTreeFragment = null;
    treeSearchActive = false;
  }

  async function ensureFolderLoaded(det, { force = false } = {}) {
    if (!det) return;
    const dirFull = det.getAttribute('data-dir-full');
    if (!dirFull) return;
    if (!force) {
      if (det.getAttribute('data-loaded') === '1') return;
      if (det._loadingPromise) return det._loadingPromise;
    }

    const ul = det.querySelector(':scope > ul.mdv-folder-children');
    if (!ul) return;
    if (!force && ul.children.length === 0) {
      ul.innerHTML = '<li class="mdv-tree-loading">Cargando...</li>';
    }

    const activeFile = activeMdPane()?.filePath || '';
    const p = (async () => {
      try {
        const res = await fetch(
          `/api/tree?dir=${encodeURIComponent(dirFull)}&active=${encodeURIComponent(activeFile)}&_t=${Date.now()}`,
          { cache: 'no-store' }
        );
        if (!res.ok) {
          ul.innerHTML = '<li class="mdv-tree-empty">No se pudo leer la carpeta</li>';
          return;
        }
        const data = await res.json();
        if (!data?.ok) {
          ul.innerHTML = '<li class="mdv-tree-empty">No se pudo leer la carpeta</li>';
          return;
        }
        ul.innerHTML = data.html || '';
        det.setAttribute('data-loaded', '1');
        const cntEl = det.querySelector(':scope > summary > .mdv-folder-count');
        if (cntEl && typeof data.totalEntries === 'number') {
          cntEl.textContent = String(data.totalEntries);
          cntEl.hidden = false;
        }
        updateFileTreeMarkers({ revealActive: false });
      } catch {
        ul.innerHTML = '<li class="mdv-tree-empty">Error al leer carpeta</li>';
      } finally {
        det._loadingPromise = null;
      }
    })();

    det._loadingPromise = p;
    return p;
  }

  fileListEl?.addEventListener(
    'toggle',
    (e) => {
      const det = e.target;
      if (det instanceof HTMLDetailsElement && det.classList.contains('mdv-folder-details') && det.open) {
        if (det.getAttribute('data-loaded') !== '1') {
          ensureFolderLoaded(det);
        }
      }
    },
    true
  );

  async function refreshFolderTreePreservingOpen({ forceRefresh = false } = {}) {
    if (!fileListEl) return 0;
    if (treeSearchActive && fileFilterEl?.value?.trim()) {
      applyFileTreeFilter(fileFilterEl.value);
      return Number(totalFilesEl?.textContent || 0);
    }

    const openDirPaths = Array.from(fileListEl.querySelectorAll('details.mdv-folder-details[open]'))
      .map((d) => d.getAttribute('data-dir-full'))
      .filter(Boolean);

    const activeFile = activeMdPane()?.filePath || '';
    const refreshQs = forceRefresh ? 'refresh=1&' : '';
    try {
      const res = await fetch(`/api/tree?${refreshQs}active=${encodeURIComponent(activeFile)}&_t=${Date.now()}`, {
        cache: 'no-store'
      });
      if (!res.ok) return Number(totalFilesEl?.textContent || 0);
      const data = await res.json();
      if (!data?.ok) return Number(totalFilesEl?.textContent || 0);

      resetTreeSearchSnapshot();
      fileListEl.innerHTML = data.html || '';
      if (totalFilesEl && typeof data.totalEntries === 'number') {
        totalFilesEl.textContent = String(data.totalEntries);
      }

      // Restore previously opened folders in top-down order so nested open folders also reload cleanly
      for (const dirPath of openDirPaths) {
        const matchDet = Array.from(fileListEl.querySelectorAll('details.mdv-folder-details')).find(
          (d) => d.getAttribute('data-dir-full') === dirPath
        );
        if (matchDet) {
          matchDet.open = true;
          if (matchDet.getAttribute('data-loaded') !== '1') {
            await ensureFolderLoaded(matchDet);
          }
        }
      }
      updateFileTreeMarkers({ revealActive: false });
      return typeof data.totalEntries === 'number' ? data.totalEntries : 0;
    } catch {
      return Number(totalFilesEl?.textContent || 0);
    }
  }

  async function refreshMarkdownList({ announce = true } = {}) {
    const countNum = await refreshFolderTreePreservingOpen({ forceRefresh: true });
    const mp = activeMdPane();
    if (mp) {
      await loadDocumentInPane(mp.id, mp.filePath || '', { preserveScroll: true, isLiveReload: false });
    }
    if (countNum >= 1 && document.body.classList.contains('hide-files')) {
      document.body.classList.remove('hide-files');
      btnFiles?.classList.add('is-active');
      localStorage.setItem('mdv-hide-files', '0');
      requestAnimationFrame(() => fitAllTerminals());
    }
    if (announce) {
      showToast('Explorador Markdown actualizado');
    }
  }

  btnFiles?.addEventListener('click', toggleFilesPanel);
  btnMdRefresh?.addEventListener('click', () => refreshMarkdownList({ announce: true }));
  btnTreeRefresh?.addEventListener('click', () => refreshMarkdownList({ announce: true }));
  btnToc?.addEventListener('click', toggleTocPanel);
  btnFocusTermZone?.addEventListener('click', () => setFocusZone('terminal', focusedTermPaneId));
  btnToggleSideZone?.addEventListener('click', () => toggleSideZone(true));
  btnWide?.addEventListener('click', toggleWideMode);
  btnSplitV?.addEventListener('click', () => splitMarkdownPane(focusedMdPaneId, 'vertical'));
  btnSplitH?.addEventListener('click', () => splitMarkdownPane(focusedMdPaneId, 'horizontal'));
  btnTermV?.addEventListener('click', () => {
    closeTermMoreMenu({ restoreTerminalFocus: false });
    splitTerminalPane(focusedTermPaneId, 'vertical');
  });
  btnTermH?.addEventListener('click', () => {
    closeTermMoreMenu({ restoreTerminalFocus: false });
    splitTerminalPane(focusedTermPaneId, 'horizontal');
  });
  btnTermZoomMenu?.addEventListener('click', () => {
    closeTermMoreMenu({ restoreTerminalFocus: false });
    toggleZoomTerminalPane(focusedTermPaneId);
  });
  btnSearch?.addEventListener('click', () => openSearchBar());
  btnSettings?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    toggleSettingsMenu();
  });
  btnCheckUpdates?.addEventListener('click', () => {
    closeSettingsMenu({ restoreTerminalFocus: false });
    if (latestUpdateInfo?.updateAvailable) {
      openUpdateModal(latestUpdateInfo);
    } else {
      checkForAppUpdates({ manual: true });
    }
  });
  async function refreshErrorLogBadgeCount() {
    try {
      const res = await fetch('/api/error-log?limit=1', { cache: 'no-store' });
      if (!res.ok) return;
      const data = await res.json();
      if (data?.ok) {
        updateErrorLogsBadgeUi(data.totalEntries || 0);
      }
    } catch {}
  }

  function formatBytesShort(bytes) {
    const n = Number(bytes) || 0;
    if (n < 1024) return `${n} B`;
    if (n < 1048576) return `${(n / 1024).toFixed(1)} KB`;
    return `${(n / 1048576).toFixed(2)} MB`;
  }

  async function openErrorLogModal() {
    if (!modalEl || !modalBodyEl) return;
    modalBodyEl.innerHTML = `
      <div class="mdv-errlog-dialog" data-errlog-dialog>
        <div class="mdv-errlog-head">
          <div class="mdv-errlog-title-wrap">
            <h3 class="mdv-errlog-title">Registro de errores y diagnósticos</h3>
            <p class="mdv-errlog-sub">Cargando eventos registrados...</p>
          </div>
        </div>
      </div>`;
    modalEl.hidden = false;

    const renderLogState = async () => {
      let data = null;
      try {
        const res = await fetch('/api/error-log?limit=150', { cache: 'no-store' });
        if (res.ok) data = await res.json();
      } catch {}
      const entries = Array.isArray(data?.entries) ? data.entries : [];
      const total = Number(data?.totalEntries) || entries.length;
      const logPath = String(data?.logPath || '');
      const sizeLabel = formatBytesShort(data?.sizeBytes || 0);
      updateErrorLogsBadgeUi(total);

      const itemsHtml = entries.length
        ? entries
            .map((e) => {
              const lvl = String(e.level || 'ERROR').toUpperCase();
              const isCrit = lvl === 'CRITICAL';
              const isWarn = lvl === 'WARN';
              const detailsStr =
                e.details !== undefined && e.details !== null
                  ? JSON.stringify(e.details, null, 2)
                  : '';
              return `
                <div class="mdv-errlog-item${isCrit ? ' is-critical' : ''}">
                  <div class="mdv-errlog-item-top">
                    <span class="mdv-errlog-level${isWarn ? ' is-warn' : ''}">${escapeHtmlText(lvl)}</span>
                    <span class="mdv-errlog-cat">${escapeHtmlText(e.category || 'ERROR')}</span>
                    <span class="mdv-errlog-meta">${escapeHtmlText(e.timestamp || '')} · ${escapeHtmlText(e.source || 'mdv')} v${escapeHtmlText(e.version || '')} (pid ${escapeHtmlText(String(e.pid || ''))})</span>
                  </div>
                  <div class="mdv-errlog-msg">${escapeHtmlText(e.message || '')}</div>
                  ${detailsStr ? `<pre class="mdv-errlog-details">${escapeHtmlText(detailsStr)}</pre>` : ''}
                </div>`;
            })
            .join('')
        : '<div class="mdv-errlog-empty">No hay errores registrados. Si vuelve a ocurrir un fallo o cierre inesperado de WebView / Canvas / PTY, quedará guardado aquí automáticamente.</div>';

      modalBodyEl.innerHTML = `
        <div class="mdv-errlog-dialog" data-errlog-dialog>
          <div class="mdv-errlog-head">
            <div class="mdv-errlog-title-wrap">
              <h3 class="mdv-errlog-title">Registro de errores (${total})</h3>
              <p class="mdv-errlog-sub">Captura fallos de WebView2/GPU ("carita triste"), pérdidas de contexto Canvas 2D, panics de Rust, errores JS y cierres anormales de PTY (${escapeHtmlText(sizeLabel)}).</p>
            </div>
            <div class="mdv-errlog-actions">
              <button type="button" id="mdv-errlog-refresh-btn" class="mdv-pane-btn">↻ Actualizar</button>
              <button type="button" id="mdv-errlog-copy-btn" class="mdv-pane-btn"${entries.length ? '' : ' disabled'}>Copiar logs</button>
              <button type="button" id="mdv-errlog-clear-btn" class="mdv-pane-btn"${total > 0 ? '' : ' disabled'}>Limpiar</button>
              <button type="button" id="mdv-errlog-close-btn" class="mdv-pane-btn">Cerrar</button>
            </div>
          </div>
          ${
            logPath
              ? `<div class="mdv-errlog-path-bar">
                  <span class="mdv-errlog-path-code" title="${escapeHtmlAttr(logPath)}">${escapeHtmlText(logPath)}</span>
                  <button type="button" id="mdv-errlog-copy-path-btn" class="mdv-pane-btn">Copiar ruta</button>
                </div>`
              : ''
          }
          <div class="mdv-errlog-list">${itemsHtml}</div>
        </div>`;

      modalBodyEl.querySelector('#mdv-errlog-refresh-btn')?.addEventListener('click', () => {
        renderLogState();
      });
      modalBodyEl.querySelector('#mdv-errlog-close-btn')?.addEventListener('click', () => {
        modalEl.hidden = true;
      });
      modalBodyEl.querySelector('#mdv-errlog-copy-path-btn')?.addEventListener('click', async () => {
        if (logPath && (await copyTextToClipboard(logPath))) {
          showToast('Ruta del archivo de log copiada');
        }
      });
      modalBodyEl.querySelector('#mdv-errlog-copy-btn')?.addEventListener('click', async () => {
        const plain = entries
          .map((e) => {
            const head = `[${e.timestamp}] [${e.level}] [${e.category}] (${e.source} v${e.version} pid=${e.pid}) ${e.message}`;
            return e.details ? `${head}\n  details: ${JSON.stringify(e.details)}` : head;
          })
          .join('\n');
        if (plain && (await copyTextToClipboard(plain))) {
          showToast('Registro de errores copiado al portapapeles');
        }
      });
      modalBodyEl.querySelector('#mdv-errlog-clear-btn')?.addEventListener('click', async () => {
        try {
          await fetch('/api/error-log/clear', { method: 'POST' });
          updateErrorLogsBadgeUi(0);
          showToast('Registro de errores limpiado');
          renderLogState();
        } catch {}
      });
    };

    await renderLogState();
  }

  btnErrorLogs?.addEventListener('click', () => {
    closeSettingsMenu({ restoreTerminalFocus: false });
    openErrorLogModal();
  });
  btnHelp?.addEventListener('click', () => {
    closeSettingsMenu({ restoreTerminalFocus: false });
    toggleHelpModal();
  });

  // File Tree Expand / Collapse & Quick Search Filter
  expandTreeBtn?.addEventListener('click', async () => {
    if (!fileListEl) return;
    // Expand currently visible closed folders one level at a time (capped to keep large Home dirs instant)
    const closedVisible = Array.from(fileListEl.querySelectorAll('details.mdv-folder-details:not([open])'))
      .filter((d) => {
        const parentDet = d.parentElement?.closest('details.mdv-folder-details');
        return !parentDet || parentDet.open;
      })
      .slice(0, 20);
    for (const det of closedVisible) {
      det.open = true;
    }
    await Promise.all(
      closedVisible
        .filter((d) => d.getAttribute('data-loaded') !== '1')
        .map((d) => ensureFolderLoaded(d))
    );
  });
  collapseTreeBtn?.addEventListener('click', () => {
    fileListEl?.querySelectorAll('details.mdv-folder-details[open]').forEach((d) => {
      d.open = false;
    });
  });

  function applyFileTreeFilter(rawFilter) {
    if (!fileListEl) return;
    const q = (rawFilter || '').trim();
    clearTimeout(treeSearchTimer);
    if (treeSearchAbort) {
      try { treeSearchAbort.abort(); } catch {}
      treeSearchAbort = null;
    }

    if (!q) {
      if (treeSearchActive && savedTreeFragment) {
        fileListEl.replaceChildren(savedTreeFragment);
        savedTreeFragment = null;
        treeSearchActive = false;
        updateFileTreeMarkers({ revealActive: false });
      }
      if (focusZone === 'files') {
        const items = getNavigableTreeItems();
        setTreeCursor(items[0] || null);
      }
      return;
    }

    if (!treeSearchActive) {
      savedTreeFragment = document.createDocumentFragment();
      while (fileListEl.firstChild) {
        savedTreeFragment.appendChild(fileListEl.firstChild);
      }
      treeSearchActive = true;
    }

    fileListEl.innerHTML = '<li class="mdv-tree-loading">Buscando...</li>';
    treeSearchTimer = setTimeout(async () => {
      const ctrl = new AbortController();
      treeSearchAbort = ctrl;
      const activeFile = activeMdPane()?.filePath || '';
      try {
        const res = await fetch(
          `/api/tree-search?q=${encodeURIComponent(q)}&active=${encodeURIComponent(activeFile)}&_t=${Date.now()}`,
          { cache: 'no-store', signal: ctrl.signal }
        );
        if (!res.ok) return;
        const data = await res.json();
        if (ctrl.signal.aborted || !treeSearchActive) return;
        fileListEl.innerHTML = data?.html || '<li class="mdv-tree-empty">Sin coincidencias .md</li>';
        updateFileTreeMarkers({ revealActive: false });
        if (focusZone === 'files') {
          const items = getNavigableTreeItems();
          setTreeCursor(items[0] || null);
        }
      } catch (err) {
        if (err?.name !== 'AbortError' && treeSearchActive) {
          fileListEl.innerHTML = '<li class="mdv-tree-empty">Error al filtrar</li>';
        }
      }
    }, 140);
  }

  fileFilterEl?.addEventListener('input', () => applyFileTreeFilter(fileFilterEl.value));
  fileFilterEl?.addEventListener('keydown', (e) => {
    if (e.key === 'Escape') {
      e.preventDefault();
      fileFilterEl.value = '';
      applyFileTreeFilter('');
      fileFilterEl.blur();
      setFocusZone('files', null, false);
    } else if (e.key === 'ArrowDown') {
      e.preventDefault();
      fileFilterEl.blur();
      setFocusZone('files', null, false);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      const firstVisible = fileListEl?.querySelector('.mdv-file-item:not([hidden])');
      const targetPath = firstVisible?.getAttribute('data-file-path');
      if (targetPath) {
        fileFilterEl.blur();
        if (e.altKey || e.shiftKey) {
          splitMarkdownPane(focusedMdPaneId, 'vertical', targetPath);
        } else {
          const md = activeMdPane();
          if (md) {
            loadDocumentInPane(md.id, targetPath, { pushState: true });
            setFocusZone('markdown', md.id, false);
          }
        }
      }
    }
  });

  // Carousels & Mermaid
  function initCarouselsForPane(pane) {
    pane.carouselControllers.length = 0;
    pane.article.querySelectorAll('[data-carousel]').forEach((carousel, idx) => {
      const id = carousel.getAttribute('data-carousel-id') || String(idx);
      const slides = Array.from(carousel.querySelectorAll('.mdv-carousel-slide'));
      const dots = Array.from(carousel.querySelectorAll('.mdv-carousel-dot'));
      const prevBtn = carousel.querySelector('[data-carousel-prev]');
      const nextBtn = carousel.querySelector('[data-carousel-next]');
      const currentEl = carousel.querySelector('[data-carousel-current]');
      if (slides.length === 0) return;

      let active = Math.min(pane.carouselState.get(id) || 0, slides.length - 1);

      const goTo = (nextIdx) => {
        active = (nextIdx + slides.length) % slides.length;
        pane.carouselState.set(id, active);
        slides.forEach((s, i) => {
          const isAct = i === active;
          s.classList.toggle('is-active', isAct);
          s.setAttribute('aria-hidden', isAct ? 'false' : 'true');
        });
        dots.forEach((d, i) => d.classList.toggle('is-active', i === active));
        if (currentEl) currentEl.textContent = String(active + 1);
        renderMermaidDiagrams(slides[active]);
      };

      if (active !== 0) goTo(active);

      prevBtn?.addEventListener('click', () => goTo(active - 1));
      nextBtn?.addEventListener('click', () => goTo(active + 1));
      dots.forEach((dot) => {
        dot.addEventListener('click', () => goTo(Number(dot.getAttribute('data-slide-to') || 0)));
      });

      carousel.addEventListener('keydown', (e) => {
        if (e.key === 'ArrowLeft' && !e.altKey) {
          e.preventDefault();
          goTo(active - 1);
        } else if (e.key === 'ArrowRight' && !e.altKey) {
          e.preventDefault();
          goTo(active + 1);
        }
      });

      let startX = null;
      carousel.addEventListener('pointerdown', (e) => {
        if (e.target.closest('button, a, pre, code')) return;
        startX = e.clientX;
      });
      carousel.addEventListener('pointerup', (e) => {
        if (startX === null) return;
        const dx = e.clientX - startX;
        startX = null;
        if (Math.abs(dx) > 48) {
          goTo(dx < 0 ? active + 1 : active - 1);
        }
      });

      pane.carouselControllers.push({
        el: carousel,
        prev: () => goTo(active - 1),
        next: () => goTo(active + 1)
      });
    });
  }

  function findVisibleCarouselInPane(pane) {
    if (!pane) return null;
    const scrollerRect = pane.scroller.getBoundingClientRect();
    let best = null;
    let bestOverlap = 0;
    for (const ctrl of pane.carouselControllers) {
      const rect = ctrl.el.getBoundingClientRect();
      const overlap = Math.min(rect.bottom, scrollerRect.bottom) - Math.max(rect.top, scrollerRect.top);
      if (overlap > bestOverlap && overlap > 60) {
        bestOverlap = overlap;
        best = ctrl;
      }
    }
    return best;
  }

  async function renderMermaidDiagrams(scope) {
    if (!window.mermaid || !scope) return;
    const isLight = currentThemeName() === 'light';
    window.mermaid.initialize({
      startOnLoad: false,
      theme: isLight ? 'default' : 'dark',
      securityLevel: 'loose',
      fontFamily: '"Segoe UI Variable Text", "Segoe UI", Inter, sans-serif'
    });

    const cards = Array.from(scope.querySelectorAll('[data-mermaid-card]'));
    for (let i = 0; i < cards.length; i++) {
      const card = cards[i];
      const parentSlide = card.closest('.mdv-carousel-slide');
      if (parentSlide && !parentSlide.classList.contains('is-active')) continue;

      const rawEl = card.querySelector('.mdv-mermaid-raw code');
      const stageEl = card.querySelector('[data-mermaid-stage]');
      if (!rawEl || !stageEl) continue;
      const source = rawEl.textContent || '';
      try {
        const uid = `mdv-mmd-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`;
        const { svg } = await window.mermaid.render(uid, source);
        stageEl.innerHTML = svg;
      } catch (err) {
        stageEl.innerHTML = `<pre style="color:#ef4444;font-size:0.82rem">${err?.message || 'Error en diagrama Mermaid'}</pre>`;
      }
    }
  }

  // Search in Focused Markdown Pane
  let searchHits = [];
  let activeHitIdx = -1;
  let lastQuery = '';

  function clearSearchHighlights() {
    for (const mp of mdPanes.values()) {
      mp.article.querySelectorAll('mark.mdv-search-hit').forEach((mark) => {
        const parent = mark.parentNode;
        if (!parent) return;
        parent.replaceChild(document.createTextNode(mark.textContent || ''), mark);
        parent.normalize();
      });
    }
    searchHits = [];
    activeHitIdx = -1;
    if (searchCountEl) searchCountEl.textContent = '0 / 0';
  }

  function highlightQuery(query) {
    clearSearchHighlights();
    lastQuery = query;
    const pane = activeMdPane();
    if (!query || !pane) return;

    const lowerQ = query.toLowerCase();
    const walker = document.createTreeWalker(pane.article, NodeFilter.SHOW_TEXT, {
      acceptNode(node) {
        if (!node.nodeValue || !node.nodeValue.trim()) return NodeFilter.FILTER_REJECT;
        const p = node.parentElement;
        if (!p || p.closest('script, style, .mdv-mermaid-raw, .mdv-code-header, .mdv-mermaid-bar')) {
          return NodeFilter.FILTER_REJECT;
        }
        return node.nodeValue.toLowerCase().includes(lowerQ)
          ? NodeFilter.FILTER_ACCEPT
          : NodeFilter.FILTER_REJECT;
      }
    });

    const textNodes = [];
    while (walker.nextNode()) textNodes.push(walker.currentNode);

    for (const textNode of textNodes) {
      const val = textNode.nodeValue || '';
      const frag = document.createDocumentFragment();
      let pos = 0;
      let idx;
      const lowerVal = val.toLowerCase();
      while ((idx = lowerVal.indexOf(lowerQ, pos)) !== -1) {
        if (idx > pos) frag.appendChild(document.createTextNode(val.slice(pos, idx)));
        const mark = document.createElement('mark');
        mark.className = 'mdv-search-hit';
        mark.textContent = val.slice(idx, idx + query.length);
        frag.appendChild(mark);
        searchHits.push(mark);
        pos = idx + query.length;
      }
      if (pos < val.length) frag.appendChild(document.createTextNode(val.slice(pos)));
      textNode.parentNode?.replaceChild(frag, textNode);
    }

    if (searchHits.length > 0) {
      const scrollerTop = pane.scroller.getBoundingClientRect().top;
      const firstBelow = searchHits.findIndex((m) => m.getBoundingClientRect().top >= scrollerTop + 10);
      focusSearchHit(firstBelow >= 0 ? firstBelow : 0);
    } else if (searchCountEl) {
      searchCountEl.textContent = 'Sin resultados';
    }
  }

  function focusSearchHit(idx) {
    if (!searchHits.length) return;
    searchHits.forEach((m) => m.classList.remove('is-current'));
    activeHitIdx = (idx + searchHits.length) % searchHits.length;
    const hit = searchHits[activeHitIdx];
    hit.classList.add('is-current');
    const details = hit.closest('details');
    if (details && !details.open) details.open = true;
    const slide = hit.closest('.mdv-carousel-slide');
    if (slide && !slide.classList.contains('is-active')) {
      const idxAttr = Number(slide.getAttribute('data-slide-index') || 0);
      slide.closest('[data-carousel]')?.querySelector(`[data-slide-to="${idxAttr}"]`)?.click();
    }
    hit.scrollIntoView({ block: 'center', behavior: 'smooth' });
    if (searchCountEl) searchCountEl.textContent = `${activeHitIdx + 1} / ${searchHits.length}`;
  }

  function openSearchBar() {
    if (!searchBarEl || !searchInputEl) return;
    searchBarEl.hidden = false;
    searchInputEl.focus();
    searchInputEl.select();
  }

  function closeSearchBar(clearMarks = true) {
    if (searchBarEl) searchBarEl.hidden = true;
    searchInputEl?.blur();
    if (clearMarks) {
      clearSearchHighlights();
      lastQuery = '';
    }
  }

  searchInputEl?.addEventListener('input', () => highlightQuery(searchInputEl.value.trim()));
  searchInputEl?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      if (e.shiftKey) focusSearchHit(activeHitIdx - 1);
      else searchInputEl.blur();
    } else if (e.key === 'Escape') {
      e.preventDefault();
      closeSearchBar(true);
    }
  });
  searchNextBtn?.addEventListener('click', () => focusSearchHit(activeHitIdx + 1));
  searchPrevBtn?.addEventListener('click', () => focusSearchHit(activeHitIdx - 1));
  searchCloseBtn?.addEventListener('click', () => closeSearchBar(true));

  function toggleHelpModal() {
    if (!modalEl || !modalBodyEl) return;
    if (!modalEl.hidden && modalBodyEl.querySelector('[data-help-sheet]')) {
      modalEl.hidden = true;
      return;
    }
    const termShortcutsHtml = isMacPlatform
      ? `
          <div class="mdv-help-section">
            <h4>Terminales y Pestañas (macOS ⌘)</h4>
            <div class="mdv-help-row"><span>Nueva pestaña · Cambiar pestaña</span><span><kbd class="mdv-kbd">⌘N</kbd> · <kbd class="mdv-kbd">⌃Tab</kbd> o <kbd class="mdv-kbd">⌘⇧[</kbd>/<kbd class="mdv-kbd">⌘⇧]</kbd></span></div>
            <div class="mdv-help-row"><span>Inicio / fin de línea · Salto de línea</span><span><kbd class="mdv-kbd">⌘←</kbd>/<kbd class="mdv-kbd">⌘→</kbd> · <kbd class="mdv-kbd">⌥⏎</kbd></span></div>
            <div class="mdv-help-row"><span>Palabra ant./sig. · Borrar línea/pal.</span><span><kbd class="mdv-kbd">⌥←/→</kbd> · <kbd class="mdv-kbd">⌘⌫</kbd>/<kbd class="mdv-kbd">⌥⌫</kbd></span></div>
            <div class="mdv-help-row"><span>Moverse entre paneles y zonas</span><span><kbd class="mdv-kbd">⌘[</kbd>/<kbd class="mdv-kbd">⌘]</kbd> o <kbd class="mdv-kbd">⌘⌥ + Flechas</kbd></span></div>
            <div class="mdv-help-row"><span>Cambiar tab Clickup / Calendar / Mail / GitHub</span><span><kbd class="mdv-kbd">⌘1</kbd> · <kbd class="mdv-kbd">⌘2</kbd> · <kbd class="mdv-kbd">⌘3</kbd> · <kbd class="mdv-kbd">⌘4</kbd></span></div>
            <div class="mdv-help-row"><span>Abrir un .md junto a la terminal</span><span><kbd class="mdv-kbd">⌘O</kbd></span></div>
            <div class="mdv-help-row"><span>En el buscador: navegar resultados</span><span><kbd class="mdv-kbd">↑ ↓</kbd> · <kbd class="mdv-kbd">Ctrl+N / P</kbd> · <kbd class="mdv-kbd">Ctrl+J / K</kbd></span></div>
            <div class="mdv-help-row"><span>Mostrar / ocultar panel lateral</span><span><kbd class="mdv-kbd">⌘B</kbd></span></div>
            <div class="mdv-help-row"><span>Cambiar Home · Preferencias</span><span><kbd class="mdv-kbd">⌘L</kbd> · <kbd class="mdv-kbd">⌘,</kbd></span></div>
            <div class="mdv-help-row"><span>Split Derecha / Abajo (zona actual)</span><span><kbd class="mdv-kbd">⌘D</kbd> (<kbd class="mdv-kbd">⌘R</kbd>) / <kbd class="mdv-kbd">⌘⇧D</kbd> (<kbd class="mdv-kbd">⌘E</kbd>)</span></div>
            <div class="mdv-help-row"><span>Nueva terminal (según espacio) / abajo · Maximizar</span><span><kbd class="mdv-kbd">⌘T</kbd> / <kbd class="mdv-kbd">⌘⇧T</kbd> · <kbd class="mdv-kbd">⌘⏎</kbd></span></div>
            <div class="mdv-help-row"><span>Buscar en la terminal</span><span><kbd class="mdv-kbd">⌘⇧F</kbd></span></div>
            <div class="mdv-help-row"><span>Mover el panel enfocado (izq / arriba / abajo / der)</span><span><kbd class="mdv-kbd">⌘⌥⇧ + Flechas</kbd></span></div>
            <div class="mdv-help-row"><span>Cerrar panel/terminal · Copiar/Pegar</span><span><kbd class="mdv-kbd">⌘W</kbd> · <kbd class="mdv-kbd">⌘C</kbd>/<kbd class="mdv-kbd">⌘V</kbd></span></div>
          </div>`
      : `
          <div class="mdv-help-section">
            <h4>Terminales y Pestañas</h4>
            <div class="mdv-help-row"><span>Nueva pestaña · Cambiar pestaña</span><span><kbd class="mdv-kbd">Ctrl+Shift+T</kbd> · <kbd class="mdv-kbd">Ctrl+Tab</kbd> / <kbd class="mdv-kbd">Alt+[ ]</kbd></span></div>
            <div class="mdv-help-row"><span>Moverse entre paneles y zonas</span><span><kbd class="mdv-kbd">Alt + ← / ↓ / ↑ / →</kbd></span></div>
            <div class="mdv-help-row"><span>Cambiar tab Clickup / Calendar / Mail / GitHub</span><span><kbd class="mdv-kbd">Alt+1..4</kbd> o <kbd class="mdv-kbd">Alt+Shift+←/→</kbd></span></div>
            <div class="mdv-help-row"><span>Abrir un .md junto a la terminal</span><span><kbd class="mdv-kbd">Alt+M</kbd> (<kbd class="mdv-kbd">Ctrl+P</kbd> fuera de la terminal)</span></div>
            <div class="mdv-help-row"><span>En el buscador: navegar resultados</span><span><kbd class="mdv-kbd">↑ ↓</kbd> · <kbd class="mdv-kbd">Ctrl+N / P</kbd> · <kbd class="mdv-kbd">Ctrl+J / K</kbd></span></div>
            <div class="mdv-help-row"><span>Mostrar / ocultar panel lateral</span><span><kbd class="mdv-kbd">Alt+B</kbd></span></div>
            <div class="mdv-help-row"><span>Split Right / Down en zona actual</span><span><kbd class="mdv-kbd">Ctrl+Alt+R</kbd> / <kbd class="mdv-kbd">Ctrl+Alt+D</kbd></span></div>
            <div class="mdv-help-row"><span>Nueva terminal (abajo o al lado según el espacio)</span><span><kbd class="mdv-kbd">Alt+T</kbd></span></div>
            <div class="mdv-help-row"><span>Forzar nuevo Split Terminal</span><span><kbd class="mdv-kbd">Alt+Shift+R</kbd> / <kbd class="mdv-kbd">Alt+Shift+D</kbd></span></div>
            <div class="mdv-help-row"><span>Maximizar / restaurar terminal</span><span><kbd class="mdv-kbd">Ctrl+Shift+X</kbd></span></div>
            <div class="mdv-help-row"><span>Buscar en la terminal</span><span><kbd class="mdv-kbd">Ctrl+Shift+F</kbd></span></div>
            <div class="mdv-help-row"><span>Mover el panel enfocado (izq / abajo / arriba / der)</span><span><kbd class="mdv-kbd">Alt+Shift+H / J / K / L</kbd></span></div>
            <div class="mdv-help-row"><span>Cerrar terminal en foco</span><span><kbd class="mdv-kbd">Ctrl+Shift+W</kbd> / <kbd class="mdv-kbd">Ctrl+Alt+W</kbd></span></div>
            <div class="mdv-help-row"><span>Copiar selección / Pegar</span><span><kbd class="mdv-kbd">Clic derecho</kbd> · <kbd class="mdv-kbd">Ctrl+Shift+C/V</kbd></span></div>
          </div>`;

    modalBodyEl.innerHTML = `
      <div data-help-sheet>
        <h3 class="mdv-help-title">
          <span>Atajos: Terminales y Markdown (Principal) | Panel Lateral [Clickup · Calendar · Mail · GitHub]</span>
          <span class="mdv-kbd">Esc / ${sc('?', '⌘/ o ?')}</span>
        </h3>
        <div class="mdv-help-grid">
          ${termShortcutsHtml}
          <div class="mdv-help-section">
            <h4>Panel Markdown (junto a las terminales)</h4>
            <div class="mdv-help-row"><span>Abrir .md · chip de la terminal · ruta clicable</span><span><kbd class="mdv-kbd">${sc('Alt+M', '⌘O')}</kbd></span></div>
            <div class="mdv-help-row"><span>Bajar / Subir · Media pág.</span><span><kbd class="mdv-kbd">j</kbd>/<kbd class="mdv-kbd">k</kbd> · <kbd class="mdv-kbd">d</kbd>/<kbd class="mdv-kbd">u</kbd></span></div>
            <div class="mdv-help-row"><span>Inicio / Final · Secciones</span><span><kbd class="mdv-kbd">gg</kbd>/<kbd class="mdv-kbd">G</kbd> · <kbd class="mdv-kbd">]]</kbd>/<kbd class="mdv-kbd">[[</kbd></span></div>
            <div class="mdv-help-row"><span>Buscar / Índice / Ancho / Tema</span><span><kbd class="mdv-kbd">${sc('/', '⌘F o /')}</kbd> · <kbd class="mdv-kbd">t</kbd> · <kbd class="mdv-kbd">w</kbd> · <kbd class="mdv-kbd">c</kbd></span></div>
            <div class="mdv-help-row"><span>Letra A+ / A− / 100%</span><span><kbd class="mdv-kbd">${sc('+', '⌘+')}</kbd> · <kbd class="mdv-kbd">${sc('-', '⌘-')}</kbd> · <kbd class="mdv-kbd">${sc('0', '⌘0')}</kbd></span></div>
          </div>
          <div class="mdv-help-section">
            <h4>Tabs Clickup y GitHub</h4>
            <div class="mdv-help-row"><span>Subir / bajar entre tareas o ramas</span><span><kbd class="mdv-kbd">j</kbd> / <kbd class="mdv-kbd">k</kbd></span></div>
            <div class="mdv-help-row"><span>Cambiar filtro de responsable / Mías · Equipo</span><span><kbd class="mdv-kbd">h</kbd> / <kbd class="mdv-kbd">l</kbd></span></div>
            <div class="mdv-help-row"><span>Agrupar (ClickUp) / Filtro PR (GitHub)</span><span><kbd class="mdv-kbd">g</kbd></span></div>
            <div class="mdv-help-row"><span>Abrir / Toggle terminal asociada</span><span><kbd class="mdv-kbd">Clic</kbd> o <kbd class="mdv-kbd">Enter</kbd></span></div>
            <div class="mdv-help-row"><span>Abrir en ClickUp / PR o rama en GitHub</span><span><kbd class="mdv-kbd">o</kbd> o <kbd class="mdv-kbd">↗</kbd></span></div>
            <div class="mdv-help-row"><span>Filtrar / Recargar</span><span><kbd class="mdv-kbd">${sc('/', '⌘F o /')}</kbd> · <kbd class="mdv-kbd">r</kbd></span></div>
          </div>
        </div>
      </div>`;
    modalEl.hidden = false;
  }

  btnHome?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    closeSettingsMenu({ restoreTerminalFocus: false });
    toggleHomeMenu();
  });

  btnTermWsl?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    toggleWslMenu(focusedTermPaneId, btnTermWsl);
  });

  btnTermInstabox?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    toggleIbxMenu();
  });

  btnTermMore?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    toggleTermMoreMenu();
  });

  document.addEventListener('submit', async (e) => {
    const form = e.target.closest?.('[data-home-manual-form]');
    if (!form) return;
    e.preventDefault();
    const inp = form.querySelector('input');
    const val = inp?.value?.trim();
    if (val) {
      await setWorkspaceHome(val);
    }
  });

  document.addEventListener(
    'pointerover',
    (e) => {
      const wtBtn = e.target.closest?.('[data-open-worktree][data-wt-exists="1"]');
      if (wtBtn) {
        const wtPath = wtBtn.getAttribute('data-open-worktree') || '';
        const srcPaneId = wtBtn.getAttribute('data-source-pane') || '';
        const srcPane = srcPaneId ? termPanes.get(srcPaneId) : null;
        const wsl = (!srcPane?.instabox && srcPane?.wslDistro) || resolveCurrentWslDistro() || '';
        if (wtPath) requestPtyPrewarm({ cwd: wtPath, wslDistro: wsl });
        return;
      }
      const wslBtn = e.target.closest?.('[data-select-wsl-distro], [data-split-wsl-distro]');
      if (wslBtn) {
        const dName =
          wslBtn.getAttribute('data-select-wsl-distro') ||
          wslBtn.getAttribute('data-split-wsl-distro') ||
          '';
        if (dName) {
          const srcPane =
            (wslState.targetPaneId && termPanes.get(wslState.targetPaneId)) || activeTermPane();
          const cwd =
            (srcPane && !srcPane.dedicatedInstabox && !parseInstaboxUri(srcPane.liveCwd) && srcPane.liveCwd) ||
            resolvePreferredCwd() ||
            '';
          requestPtyPrewarm({ cwd, wslDistro: dName });
        }
        return;
      }
      const cuItem = e.target.closest?.(
        '.mdv-cu-task-item[data-cu-task-id], .mdv-gcal-item[data-gcal-item-key], .mdv-gmail-item[data-gmail-item-key]'
      );
      if (cuItem) {
        requestPtyPrewarm(resolveTaskTerminalSpawnSpec());
      }
    },
    { passive: true }
  );

  // Delegated Clicks
  document.addEventListener('click', async (e) => {
    const selectHomeBtn = e.target.closest('[data-select-home]');
    if (selectHomeBtn) {
      e.preventDefault();
      e.stopPropagation();
      const uri = selectHomeBtn.getAttribute('data-select-home');
      if (uri) await setWorkspaceHome(uri);
      return;
    }

    const expandIbxHomeBtn = e.target.closest('[data-expand-ibx-home]');
    if (expandIbxHomeBtn) {
      e.preventDefault();
      e.stopPropagation();
      const bname = expandIbxHomeBtn.getAttribute('data-expand-ibx-home') || '';
      expandedShortcutBox = expandedShortcutBox === bname ? '' : bname;
      await renderHomePopover({ forceRefresh: false });
      return;
    }

    if (e.target.closest('[data-home-pop-refresh]')) {
      e.preventDefault();
      e.stopPropagation();
      cachedBoxShortcuts.clear();
      await renderHomePopover({ forceRefresh: true });
      return;
    }

    if (e.target.closest('[data-wsl-term-refresh]')) {
      e.preventDefault();
      e.stopPropagation();
      await renderWslTermPopover({ forceRefresh: true });
      return;
    }

    const selectWslBtn = e.target.closest('[data-select-wsl-distro]');
    if (selectWslBtn) {
      e.preventDefault();
      e.stopPropagation();
      const dName = selectWslBtn.getAttribute('data-select-wsl-distro');
      if (dName) {
        await selectWslDistro(dName, {
          targetPaneId: wslState.targetPaneId,
          switchActivePane: true
        });
      }
      return;
    }

    const splitWslBtn = e.target.closest('[data-split-wsl-distro]');
    if (splitWslBtn) {
      e.preventDefault();
      e.stopPropagation();
      const dName = splitWslBtn.getAttribute('data-split-wsl-distro');
      const srcPaneId = wslState.targetPaneId || focusedTermPaneId;
      closeWslMenu({ restoreTerminalFocus: false });
      if (dName) {
        splitTerminalPane(srcPaneId, null, '', { wslDistro: dName });
      }
      return;
    }

    const wslBadgeBtn = e.target.closest('[data-pane-wsl-badge]');
    if (wslBadgeBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = wslBadgeBtn.getAttribute('data-pane-wsl-badge');
      if (pid) {
        if (focusZone !== 'terminal' || focusedTermPaneId !== pid) {
          setFocusZone('terminal', pid, false);
        }
        toggleWslMenu(pid, wslBadgeBtn);
      }
      return;
    }

    if (e.target.closest('[data-ibx-term-refresh]')) {
      e.preventDefault();
      e.stopPropagation();
      await renderIbxTermPopover({ forceRefresh: true });
      return;
    }

    const openIbxTermBtn = e.target.closest('[data-open-ibx-term]');
    if (openIbxTermBtn) {
      e.preventDefault();
      e.stopPropagation();
      const bname = openIbxTermBtn.getAttribute('data-open-ibx-term');
      closeIbxMenu({ restoreTerminalFocus: false });
      closeHomeMenu({ restoreTerminalFocus: false });
      if (bname) {
        splitTerminalPane(focusedTermPaneId, null, '', { instabox: bname });
      }
      return;
    }

    const splitOpenBtn = e.target.closest('[data-open-in-split]');
    if (splitOpenBtn) {
      e.preventDefault();
      e.stopPropagation();
      const file = splitOpenBtn.getAttribute('data-open-in-split');
      if (file) await splitMarkdownPane(focusedMdPaneId, null, file);
      return;
    }

    const assocAcceptBtn = e.target.closest('[data-pane-assoc-accept]');
    if (assocAcceptBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = assocAcceptBtn.getAttribute('data-pane-assoc-accept');
      const tp = pid ? termPanes.get(pid) : null;
      const task = tp?.pendingTaskOffer?.task;
      if (tp && task) {
        associateExistingPaneWithTask(tp, task);
        setFocusZone('terminal', tp.id, false);
      }
      return;
    }

    const assocDismissBtn = e.target.closest('[data-pane-assoc-dismiss]');
    if (assocDismissBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = assocDismissBtn.getAttribute('data-pane-assoc-dismiss');
      const tp = pid ? termPanes.get(pid) : null;
      if (tp) {
        dismissPaneTaskAssociationPrompt(tp, { remember: true });
        if (focusZone === 'terminal' && focusedTermPaneId === tp.id) {
          requestAnimationFrame(() => tp.term?.focus?.());
        }
      }
      return;
    }

    const taskBadgeEl = e.target.closest('[data-pane-task-badge]');
    if (taskBadgeEl) {
      const pid = taskBadgeEl.getAttribute('data-pane-task-badge');
      const tp = pid ? termPanes.get(pid) : null;
      const tid = tp?.taskMeta?.id || tp?.worktreeMeta?.taskId || '';
      const taskUrl = tp?.taskMeta?.url || (tid ? findClickUpTaskById(tid)?.url : '') || '';
      if (taskUrl) {
        e.preventDefault();
        e.stopPropagation();
        await openExternalUrl(taskUrl);
        return;
      }
    }

    const ibxBadgeBtn = e.target.closest('[data-pane-ibx-badge]');
    if (ibxBadgeBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = ibxBadgeBtn.getAttribute('data-pane-ibx-badge');
      const tp = pid ? termPanes.get(pid) : null;
      if (tp?.instabox) {
        expandedShortcutBox = tp.instabox;
        if (!isHomeMenuOpen()) {
          toggleHomeMenu();
        } else {
          renderHomePopover({ forceRefresh: false });
        }
      }
      return;
    }

    const setHomeBtn = e.target.closest('[data-pane-set-home]');
    if (setHomeBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = setHomeBtn.getAttribute('data-pane-set-home');
      const tp = pid ? termPanes.get(pid) : null;
      const dir = tp?.liveCwd || tp?.cwd || '';
      if (dir) {
        await setWorkspaceHome(dir);
      }
      return;
    }

    const wtOpenBtn = e.target.closest('[data-open-worktree]');
    if (wtOpenBtn) {
      e.preventDefault();
      e.stopPropagation();
      await handleTaskWorktreeButtonClick(wtOpenBtn);
      return;
    }

    const moveItem = e.target.closest('[data-move-dir]');
    if (moveItem) {
      e.preventDefault();
      e.stopPropagation();
      if (!moveItem.disabled) {
        closeMovePopover();
        movePaneInTree(moveItem.getAttribute('data-move-pane'), moveItem.getAttribute('data-move-dir'));
      }
      return;
    }
    const moveMenuBtn = e.target.closest('[data-pane-move-menu]');
    if (moveMenuBtn) {
      e.preventDefault();
      e.stopPropagation();
      openMoveMenu(moveMenuBtn, moveMenuBtn.getAttribute('data-pane-move-menu'));
      return;
    }
    if (document.querySelector('.mdv-move-pop')) {
      closeMovePopover();
      document.querySelectorAll('[data-pane-move-menu][aria-expanded="true"]').forEach((b) => b.setAttribute('aria-expanded', 'false'));
    }
    const mdChipBtn = e.target.closest('[data-pane-md-chip]');
    if (mdChipBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = mdChipBtn.getAttribute('data-pane-md-chip');
      const path = mdChipBtn.getAttribute('data-md-path');
      const tp = termPanes.get(pid);
      if (path) {
        const it = tp?.mdAct?.items?.find((x) => x.path === path);
        if (it) it.opened = true;
        syncPaneMdChip(tp);
        await openMarkdownBeside(pid, path);
      }
      return;
    }
    const mdTocBtn = e.target.closest('[data-md-toc]');
    if (mdTocBtn) {
      e.preventDefault();
      e.stopPropagation();
      toggleMarkdownTocPopover(mdTocBtn.getAttribute('data-md-toc'));
      return;
    }
    const mdReloadBtn = e.target.closest('[data-md-reload]');
    if (mdReloadBtn) {
      e.preventDefault();
      e.stopPropagation();
      const mp = mdPanes.get(mdReloadBtn.getAttribute('data-md-reload'));
      if (mp) await loadDocumentInPane(mp.id, mp.filePath, { preserveScroll: true, isLiveReload: true });
      return;
    }
    const mdOpenBtn = e.target.closest('[data-md-open]');
    if (mdOpenBtn) {
      e.preventDefault();
      e.stopPropagation();
      openMarkdownQuickPicker();
      return;
    }
    const mdPopItem = e.target.closest('[data-md-toc-item]');
    if (mdPopItem) {
      e.preventDefault();
      e.stopPropagation();
      const host = mdPopItem.closest('[data-pane-kind="markdown"]');
      const mp = host ? mdPanes.get(host.getAttribute('data-pane-id')) : null;
      const hid = mdPopItem.getAttribute('data-md-toc-item');
      if (mp && hid) {
        mp.article.querySelector(`#${CSS.escape(hid)}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      }
      closeMarkdownTocPopovers();
      return;
    }
    if (!e.target.closest('.mdv-md-toc-pop')) closeMarkdownTocPopovers();

    const paneActionBtn = e.target.closest('[data-pane-action]');
    if (paneActionBtn) {
      const action = paneActionBtn.getAttribute('data-pane-action');
      const pid = paneActionBtn.getAttribute('data-target-pane');
      if (action === 'md-right') await splitMarkdownPane(pid, 'vertical');
      else if (action === 'md-down') await splitMarkdownPane(pid, 'horizontal');
      return;
    }

    const paneHideBtn = e.target.closest('[data-pane-hide]');
    if (paneHideBtn) {
      const pid = paneHideBtn.getAttribute('data-pane-hide');
      if (pid) hideTerminalPane(pid);
      return;
    }

    const paneZoomBtn = e.target.closest('[data-pane-zoom]');
    if (paneZoomBtn) {
      e.preventDefault();
      e.stopPropagation();
      const pid = paneZoomBtn.getAttribute('data-pane-zoom');
      if (pid) toggleZoomTerminalPane(pid);
      return;
    }

    const paneCloseBtn = e.target.closest('[data-pane-close]');
    if (paneCloseBtn) {
      const id = paneCloseBtn.getAttribute('data-pane-close');
      const kind = paneCloseBtn.getAttribute('data-close-kind');
      if (kind === 'terminal') closeTerminalPane(id);
      else closeMarkdownPane(id);
      return;
    }

    if (e.target.closest('[data-pane-sync]')) {
      toggleSyncScroll();
      return;
    }

    const tocAnchor = e.target.closest('#mdv-toc-list a');
    if (tocAnchor) {
      e.preventDefault();
      const id = tocAnchor.getAttribute('href')?.slice(1);
      const mp = activeMdPane();
      if (id && mp) {
        mp.article.querySelector(`#${CSS.escape(id)}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      }
      return;
    }

    const copyBtn = e.target.closest('[data-copy-code]');
    if (copyBtn) {
      const code = copyBtn.closest('.mdv-code-card')?.querySelector('pre code')?.textContent || '';
      await navigator.clipboard.writeText(code);
      const label = copyBtn.querySelector('span');
      const prev = label?.textContent;
      copyBtn.classList.add('is-copied');
      if (label) label.textContent = '¡Copiado!';
      setTimeout(() => {
        copyBtn.classList.remove('is-copied');
        if (label && prev) label.textContent = prev;
      }, 1500);
      return;
    }

    const codeToggle = e.target.closest('[data-mermaid-code]');
    if (codeToggle) {
      const raw = codeToggle.closest('[data-mermaid-card]')?.querySelector('.mdv-mermaid-raw');
      if (raw) raw.hidden = !raw.hidden;
      return;
    }

    const expandBtn = e.target.closest('[data-mermaid-expand]');
    if (expandBtn) {
      const svg = expandBtn.closest('[data-mermaid-card]')?.querySelector('[data-mermaid-stage]')?.innerHTML;
      if (svg && modalEl && modalBodyEl) {
        modalBodyEl.innerHTML = `<div style="min-width:65vw">${svg}</div>`;
        modalEl.hidden = false;
      }
      return;
    }

    const img = e.target.closest('[data-lightbox-img]');
    if (img && modalEl && modalBodyEl) {
      modalBodyEl.innerHTML = `<img src="${img.src}" alt="${img.alt || ''}" />`;
      modalEl.hidden = false;
      return;
    }

    if (e.target === modalEl) {
      if (!isInstallingUpdate) {
        modalEl.hidden = true;
      }
      return;
    }

    const hasActiveDomSelection =
      (window.getSelection?.()?.toString?.() || '').trim().length > 0;

    const mdLink = e.target.closest('[data-md-link]');
    if (mdLink && !e.ctrlKey && !e.metaKey) {
      if (hasActiveDomSelection) {
        e.preventDefault();
        return;
      }
      e.preventDefault();
      const url = new URL(mdLink.href, window.location.origin);
      const targetFile = url.searchParams.get('file');
      if (targetFile) {
        const hostPaneId = mdLink.closest('[data-pane-kind="markdown"]')?.getAttribute('data-pane-id');
        if (e.altKey || e.shiftKey) {
          await splitMarkdownPane(hostPaneId || focusedMdPaneId, null, targetFile);
        } else {
          const mp = (hostPaneId && mdPanes.get(hostPaneId)) || activeMdPane();
          if (mp) {
            await loadDocumentInPane(mp.id, targetFile, { pushState: true, hash: url.hash });
            setFocusZone('markdown', mp.id, false);
          }
        }
      }
      return;
    }

    const extArticleLink = e.target.closest('.mdv-article a[href], .mdv-side-zone a[href]');
    if (extArticleLink && !extArticleLink.hasAttribute('data-md-link')) {
      if (hasActiveDomSelection && !e.ctrlKey && !e.metaKey) {
        e.preventDefault();
        e.stopPropagation();
        return;
      }
      const rawHref = extArticleLink.getAttribute('href') || '';
      const normalized = normalizeTerminalUrl(rawHref);
      if (normalized) {
        e.preventDefault();
        e.stopPropagation();
        await openBrowserPicker(normalized);
        return;
      }
    }
  });

  // Right-clicking selected text or a selected link outside `.xterm` (Markdown, ClickUp, Mail, GitHub)
  // copies the selected text cleanly just like inside the terminal!
  document.addEventListener('contextmenu', async (e) => {
    if (e.target.closest('.xterm, input, textarea, [contenteditable="true"]')) return;
    const sel = window.getSelection?.()?.toString?.() || '';
    if (!sel.trim()) return;
    e.preventDefault();
    e.stopPropagation();
    await copyTextToClipboard(sel);
    try {
      window.getSelection?.()?.removeAllRanges?.();
    } catch {}
    showToast('Copiado al portapapeles');
  });

  // =========================================================================
  // GLOBAL KEYBOARD ENGINE
  // =========================================================================
  let pendingPrefix = '';
  let countPrefix = '';
  let prefixTimer = null;

  function setPending(prefix, count = countPrefix) {
    pendingPrefix = prefix;
    countPrefix = count;
    clearTimeout(prefixTimer);
    if (vimKeysEl) {
      const text = `${count}${prefix}`;
      vimKeysEl.textContent = text;
      vimKeysEl.hidden = !text;
    }
    if (prefix || count) {
      prefixTimer = setTimeout(() => resetVimPending(), 1800);
    }
  }

  function resetVimPending() {
    pendingPrefix = '';
    countPrefix = '';
    if (vimKeysEl) vimKeysEl.hidden = true;
  }

  function jumpSection(dir) {
    const pane = activeMdPane();
    if (!pane || !pane.headings.length) return;
    const scrollerTop = pane.scroller.getBoundingClientRect().top;
    if (dir > 0) {
      const next = pane.headings.find((h) => h.getBoundingClientRect().top > scrollerTop + 28);
      (next || pane.headings[pane.headings.length - 1]).scrollIntoView({ behavior: 'smooth', block: 'start' });
    } else {
      const prev = [...pane.headings].reverse().find((h) => h.getBoundingClientRect().top < scrollerTop - 12);
      (prev || pane.headings[0]).scrollIntoView({ behavior: 'smooth', block: 'start' });
    }
  }

  function switchSiblingFile(dir) {
    const pane = activeMdPane();
    if (!fileListEl || !pane) return;
    const items = Array.from(fileListEl.querySelectorAll('.mdv-file-item'));
    if (items.length <= 1) return;
    const curIdx = items.findIndex((li) => li.getAttribute('data-file-path') === pane.filePath);
    const nextIdx = ((curIdx >= 0 ? curIdx : 0) + dir + items.length) % items.length;
    const pathAttr = items[nextIdx].getAttribute('data-file-path');
    if (pathAttr) loadDocumentInPane(pane.id, pathAttr, { pushState: true });
  }

  async function handleGlobalKeydownAsync(e) {
      if (isBrowserPickerOpen()) {
        await handleBrowserPickerKeydown(e);
        return;
      }
      if (activeOpenCombobox) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          activeOpenCombobox.close({ restoreTerminalFocus: !isSettingsMenuOpen() });
        }
        return;
      }
      if (isSettingsMenuOpen()) {
        if (
          e.key === 'Escape' ||
          (isMacPlatform && e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey && e.code === 'Comma')
        ) {
          e.preventDefault();
          e.stopPropagation();
          closeSettingsMenu({ restoreTerminalFocus: true });
        }
        return;
      }
      if (isHomeMenuOpen()) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          closeHomeMenu({ restoreTerminalFocus: true });
          return;
        }
        const isToggleHomeShortcut =
          isMacPlatform && e.metaKey && !e.ctrlKey && !e.altKey && !e.shiftKey && e.code === 'KeyL';
        if (!isToggleHomeShortcut) {
          return;
        }
      }
      if (isWslMenuOpen()) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          closeWslMenu({ restoreTerminalFocus: true });
        }
        return;
      }
      if (isIbxMenuOpen()) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          closeIbxMenu({ restoreTerminalFocus: true });
        }
        return;
      }
      if (isTermMoreMenuOpen()) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          closeTermMoreMenu({ restoreTerminalFocus: true });
        }
        return;
      }
      if (isCuSessionsMenuOpen()) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          closeTaskClaudeSessionsMenu({ restoreTerminalFocus: true });
        }
        return;
      }
      if (isCuTagMenuOpen()) {
        if (e.key === 'Escape') {
          e.preventDefault();
          e.stopPropagation();
          closeClickUpTagPopover({ restoreTerminalFocus: true });
        }
        return;
      }
      if (modalEl && !modalEl.hidden && e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        if (!isInstallingUpdate) {
          if (modalBodyEl?.querySelector('[data-update-dialog]') && latestUpdateInfo?.latestVersion) {
            dismissUpdateNotice(latestUpdateInfo.latestVersion);
          }
          modalEl.hidden = true;
          if (focusZone === 'terminal') {
            activeTermPane()?.term?.focus?.();
          }
        }
        return;
      }
      const isAltGraph = Boolean(e.getModifierState && e.getModifierState('AltGraph'));
      // Fast path ONLY when zero modifiers (including AltGraph!) are active inside terminal
      if (focusZone === 'terminal' && !e.altKey && !e.ctrlKey && !e.metaKey && !isAltGraph) {
        return;
      }
      const inXterm = Boolean(e.target?.closest?.('.xterm'));
      const inInput = !inXterm && Boolean(e.target?.matches?.('input, textarea, select'));
      const isCtrlAlt = (e.ctrlKey && e.altKey && !e.metaKey) || (!inInput && isAltGraph && !e.metaKey);

      // Ctrl+Tab / Ctrl+Shift+Tab (Windows, Linux & macOS ⌃Tab) => cycle workspace tabs
      if (e.ctrlKey && !e.altKey && !e.metaKey && e.code === 'Tab') {
        e.preventDefault();
        e.stopPropagation();
        resetVimPending();
        cycleWorkspaceTab(e.shiftKey ? -1 : 1);
        return;
      }

      // macOS Command (⌘) unified shortcut system
      if (isMacPlatform && e.metaKey && !e.ctrlKey) {
        const kLow = e.key ? e.key.toLowerCase() : '';
        const arrowDirMap = {
          ArrowLeft: 'left',
          ArrowRight: 'right',
          ArrowDown: 'down',
          ArrowUp: 'up'
        };

        // ⌘⌥⇧ + Flechas => mover el panel enfocado (⌘⌥ + Flechas sin Shift mueve el foco)
        if (e.altKey && e.shiftKey && arrowDirMap[e.code]) {
          e.preventDefault();
          e.stopPropagation();
          resetVimPending();
          moveFocusedPane(arrowDirMap[e.code]);
          return;
        }

        // ⌘⌥ + Flechas => spatial navigation between terminal splits & side panel from anywhere
        if (e.altKey && !e.shiftKey && arrowDirMap[e.code]) {
          e.preventDefault();
          e.stopPropagation();
          resetVimPending();
          handleSpatialFocusNavigation(arrowDirMap[e.code]);
          return;
        }

        if (!e.altKey) {
          if (isNativeMacHost && !e.shiftKey && (e.code === 'KeyQ' || kLow === 'q')) {
            e.preventDefault();
            e.stopPropagation();
            window.__mdvFlushBeforeNativeClose?.();
            return;
          }

          // ⌘N => open new workspace tab
          if (!e.shiftKey && (e.code === 'KeyN' || kLow === 'n')) {
            e.preventDefault();
            e.stopPropagation();
            resetVimPending();
            createWorkspaceTab();
            return;
          }

          // ⌘[ / ⌘] => spatial focus left / right; ⌘⇧[ / ⌘⇧] => switch workspace tab
          if (e.code === 'BracketLeft' || e.code === 'BracketRight') {
            e.preventDefault();
            e.stopPropagation();
            resetVimPending();
            if (e.shiftKey) {
              cycleWorkspaceTab(e.code === 'BracketRight' ? 1 : -1);
            } else {
              handleSpatialFocusNavigation(e.code === 'BracketLeft' ? 'left' : 'right');
            }
            return;
          }

          // Outside terminal & text inputs, ⌘ + Flechas also navigates panels (inside terminal/inputs, ⌘+←/→ moves in editable text!)
          if (!inXterm && !inInput && !e.shiftKey && arrowDirMap[e.code]) {
            e.preventDefault();
            e.stopPropagation();
            resetVimPending();
            handleSpatialFocusNavigation(arrowDirMap[e.code]);
            return;
          }

          // ⌘W / ⌘⇧W => close focused terminal split or Markdown split
          if (e.code === 'KeyW' || kLow === 'w') {
            e.preventDefault();
            e.stopPropagation();
            if (focusZone === 'terminal' && focusedTermPaneId) {
              const curTerm = termPanes.get(focusedTermPaneId);
              if (curTerm && !curTerm.isHidden) {
                closeTerminalPane(curTerm.id);
              }
            } else if (focusedMdPaneId) {
              closeMarkdownPane(focusedMdPaneId);
            }
            return;
          }

          // ⌘⏎ (Cmd+Enter) or ⌘⇧X => maximize / restore focused terminal
          if (
            (!e.shiftKey && !inInput && e.code === 'Enter') ||
            (e.shiftKey && (e.code === 'KeyX' || kLow === 'x'))
          ) {
            e.preventDefault();
            e.stopPropagation();
            toggleZoomTerminalPane(focusedTermPaneId);
            return;
          }

          // ⌘D or ⌘R => context-aware Split Right (Terminal or Markdown)
          if (!e.shiftKey && (e.code === 'KeyD' || e.code === 'KeyR' || kLow === 'd' || kLow === 'r')) {
            e.preventDefault();
            e.stopPropagation();
            if (focusZone === 'terminal') {
              splitTerminalPane(focusedTermPaneId, 'vertical');
            } else {
              const selFile =
                focusZone === 'files' && treeCursorEl?.classList.contains('mdv-file-item')
                  ? treeCursorEl.getAttribute('data-file-path')
                  : null;
              await splitMarkdownPane(focusedMdPaneId, 'vertical', selFile);
            }
            return;
          }

          // ⌘⇧D or ⌘E => context-aware Split Down (Terminal or Markdown)
          if (
            (e.shiftKey && (e.code === 'KeyD' || kLow === 'd')) ||
            (!e.shiftKey && (e.code === 'KeyE' || kLow === 'e'))
          ) {
            e.preventDefault();
            e.stopPropagation();
            if (focusZone === 'terminal') {
              splitTerminalPane(focusedTermPaneId, 'horizontal');
            } else {
              const selFile =
                focusZone === 'files' && treeCursorEl?.classList.contains('mdv-file-item')
                  ? treeCursorEl.getAttribute('data-file-path')
                  : null;
              await splitMarkdownPane(focusedMdPaneId, 'horizontal', selFile);
            }
            return;
          }

          // ⌘T / ⌘⇧T => force new Terminal Split Right / Down from anywhere
          if (e.code === 'KeyT' || kLow === 't') {
            e.preventDefault();
            e.stopPropagation();
            splitTerminalPane(focusedTermPaneId, e.shiftKey ? 'horizontal' : null);
            return;
          }

          // ⌘1..⌘3 => switch side tab (Clickup / Calendar / Mail)
          if (!e.shiftKey && e.code === 'Digit1') {
            e.preventDefault();
            e.stopPropagation();
            switchSideTab('clickup', { focusTab: true });
            return;
          }
          if (!e.shiftKey && e.code === 'Digit2') {
            e.preventDefault();
            e.stopPropagation();
            switchSideTab('calendar', { focusTab: true });
            return;
          }
          if (!e.shiftKey && e.code === 'Digit3') {
            e.preventDefault();
            e.stopPropagation();
            switchSideTab('mail', { focusTab: true });
            return;
          }
          if (!e.shiftKey && e.code === 'Digit4') {
            e.preventDefault();
            e.stopPropagation();
            switchSideTab('github', { focusTab: true });
            return;
          }
          // ⌘O => buscador rápido de Markdown
          if (!e.shiftKey && (e.code === 'KeyO' || kLow === 'o')) {
            e.preventDefault();
            e.stopPropagation();
            openMarkdownQuickPicker();
            return;
          }

          // ⌘B => show / hide side panel
          if (!e.shiftKey && (e.code === 'KeyB' || kLow === 'b')) {
            e.preventDefault();
            e.stopPropagation();
            toggleSideZone(true);
            return;
          }

          // ⌘L => open / close Home Local / Instabox menu
          if (!e.shiftKey && (e.code === 'KeyL' || kLow === 'l')) {
            e.preventDefault();
            e.stopPropagation();
            toggleHomeMenu();
            return;
          }

          // ⌘P => quick Markdown file filter
          if (!e.shiftKey && (e.code === 'KeyP' || kLow === 'p')) {
            e.preventDefault();
            e.stopPropagation();
            openMarkdownQuickPicker();
            return;
          }

          // ⌘F => search in active side tab or open Markdown search bar
          if (!e.shiftKey && (e.code === 'KeyF' || kLow === 'f')) {
            e.preventDefault();
            e.stopPropagation();
            if (activeSideTab === 'clickup' && !document.body.classList.contains('hide-side-zone')) {
              cuSearchInput?.focus();
              cuSearchInput?.select();
            } else if (activeSideTab === 'calendar' && !document.body.classList.contains('hide-side-zone')) {
              gcalSearchInput?.focus();
              gcalSearchInput?.select();
            } else if (activeSideTab === 'mail' && !document.body.classList.contains('hide-side-zone')) {
              gmailSearchInput?.focus();
              gmailSearchInput?.select();
            } else if (activeSideTab === 'github' && !document.body.classList.contains('hide-side-zone')) {
              ghSearchInput?.focus();
              ghSearchInput?.select();
            } else {
              if (document.body.classList.contains('hide-side-zone')) toggleSideZone(false);
              openSearchBar();
            }
            return;
          }

          // ⌘, => Preferences popover; ⌘/ => Help modal
          if (!e.shiftKey && e.code === 'Comma') {
            e.preventDefault();
            e.stopPropagation();
            toggleSettingsMenu();
            return;
          }
          if (!e.shiftKey && e.code === 'Slash') {
            e.preventDefault();
            e.stopPropagation();
            toggleHelpModal();
            return;
          }

          // ⌘+ / ⌘- / ⌘0 => adjust font size (pt) from anywhere
          if (e.code === 'Equal' || e.code === 'NumpadAdd' || e.key === '+') {
            e.preventDefault();
            e.stopPropagation();
            stepFontPt(1);
            return;
          }
          if (!e.shiftKey && (e.code === 'Minus' || e.code === 'NumpadSubtract' || e.key === '-')) {
            e.preventDefault();
            e.stopPropagation();
            stepFontPt(-1);
            return;
          }
          if (!e.shiftKey && (e.code === 'Digit0' || e.code === 'Numpad0')) {
            e.preventDefault();
            e.stopPropagation();
            applyFontPt(11, true);
            return;
          }

          if (!inXterm && !e.shiftKey && (e.code === 'KeyC' || kLow === 'c')) {
            const el = e.target;
            const isTextInput =
              inInput && el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA');
            if (isTextInput && typeof el.selectionStart === 'number') {
              const sel = (el.value || '').slice(el.selectionStart, el.selectionEnd);
              if (sel) {
                e.preventDefault();
                await copyTextToClipboard(sel);
              }
              return;
            }
            const winSel = window.getSelection?.()?.toString?.() || '';
            if (winSel) {
              e.preventDefault();
              await copyTextToClipboard(winSel);
              return;
            }
          }

          if (isNativeMacHost && !inXterm && !e.shiftKey) {
            const el = e.target;
            const isTextInput =
              inInput && el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA');
            if (e.code === 'KeyA' || kLow === 'a') {
              if (isTextInput && typeof el.select === 'function') {
                e.preventDefault();
                el.select();
                return;
              }
            } else if (e.code === 'KeyC' || kLow === 'c') {
              if (isTextInput && typeof el.selectionStart === 'number') {
                const sel = (el.value || '').slice(el.selectionStart, el.selectionEnd);
                if (sel) {
                  e.preventDefault();
                  await copyTextToClipboard(sel);
                }
                return;
              }
              const winSel = window.getSelection?.()?.toString?.() || '';
              if (winSel) {
                e.preventDefault();
                await copyTextToClipboard(winSel);
                return;
              }
            } else if ((e.code === 'KeyX' || kLow === 'x') && isTextInput && !el.readOnly && !el.disabled) {
              if (typeof el.selectionStart === 'number' && el.selectionStart !== el.selectionEnd) {
                e.preventDefault();
                const start = el.selectionStart;
                const end = el.selectionEnd;
                const val = el.value || '';
                await copyTextToClipboard(val.slice(start, end));
                el.value = val.slice(0, start) + val.slice(end);
                el.selectionStart = el.selectionEnd = start;
                el.dispatchEvent(new Event('input', { bubbles: true }));
                return;
              }
            } else if ((e.code === 'KeyV' || kLow === 'v') && isTextInput && !el.readOnly && !el.disabled) {
              e.preventDefault();
              const clip = await readTextFromClipboard();
              if (clip) {
                const val = el.value || '';
                const start = typeof el.selectionStart === 'number' ? el.selectionStart : val.length;
                const end = typeof el.selectionEnd === 'number' ? el.selectionEnd : val.length;
                el.value = val.slice(0, start) + clip + val.slice(end);
                const nextPos = start + clip.length;
                try {
                  el.selectionStart = el.selectionEnd = nextPos;
                } catch {}
                el.dispatchEvent(new Event('input', { bubbles: true }));
              }
              return;
            } else if ((e.code === 'KeyV' || kLow === 'v') && !inInput && focusZone === 'terminal') {
              const tp = activeTermPane();
              if (tp && !tp.isHidden) {
                e.preventDefault();
                e.stopPropagation();
                tp.term?.focus?.();
                const clip = await readTextFromClipboard();
                if (clip && typeof tp.pasteText === 'function') {
                  tp.pasteText(clip);
                }
                return;
              }
            }
          }
        }
      }

      // New workspace tab with Ctrl+Shift+T (Windows / Linux)
      if (
        !isMacPlatform &&
        e.ctrlKey &&
        e.shiftKey &&
        !e.altKey &&
        !e.metaKey &&
        (e.code === 'KeyT' || e.key?.toLowerCase() === 't')
      ) {
        e.preventDefault();
        e.stopPropagation();
        resetVimPending();
        createWorkspaceTab();
        return;
      }

      // Close focused terminal with Ctrl+Shift+W
      if (!isMacPlatform && e.ctrlKey && e.shiftKey && !e.altKey && !e.metaKey && (e.code === 'KeyW' || e.key?.toLowerCase() === 'w')) {
        e.preventDefault();
        e.stopPropagation();
        if (focusZone === 'terminal' && focusedTermPaneId) {
          const curTerm = termPanes.get(focusedTermPaneId);
          if (curTerm && !curTerm.isHidden) {
            closeTerminalPane(curTerm.id);
          }
        }
        return;
      }

      // Toggle maximize focused terminal with Ctrl+Shift+X
      if (!isMacPlatform && e.ctrlKey && e.shiftKey && !e.altKey && !e.metaKey && (e.code === 'KeyX' || e.key?.toLowerCase() === 'x')) {
        e.preventDefault();
        e.stopPropagation();
        toggleZoomTerminalPane(focusedTermPaneId);
        return;
      }

      // 1. Context-aware Ctrl+Alt+R / Ctrl+Alt+D Splits (Windows / Linux):
      //    - In Terminal Zone => splits Terminal Zone (Right / Down)!
      //    - In Markdown / Files Zone => splits Markdown Zone (Right / Down)!
      if (!isMacPlatform && isCtrlAlt) {
        if ((e.shiftKey && e.code === 'KeyR') || e.code === 'KeyT') {
          e.preventDefault();
          e.stopPropagation();
          splitTerminalPane(focusedTermPaneId, 'vertical');
          return;
        }
        if ((e.shiftKey && e.code === 'KeyD') || e.code === 'KeyB') {
          e.preventDefault();
          e.stopPropagation();
          splitTerminalPane(focusedTermPaneId, 'horizontal');
          return;
        }
        if (!e.shiftKey && (e.code === 'KeyR' || e.key?.toLowerCase() === 'r')) {
          e.preventDefault();
          e.stopPropagation();
          if (focusZone === 'terminal') {
            splitTerminalPane(focusedTermPaneId, 'vertical');
          } else {
            const selFile =
              focusZone === 'files' && treeCursorEl?.classList.contains('mdv-file-item')
                ? treeCursorEl.getAttribute('data-file-path')
                : null;
            await splitMarkdownPane(focusedMdPaneId, 'vertical', selFile);
          }
          return;
        }
        if (!e.shiftKey && (e.code === 'KeyD' || e.key?.toLowerCase() === 'd')) {
          e.preventDefault();
          e.stopPropagation();
          if (focusZone === 'terminal') {
            splitTerminalPane(focusedTermPaneId, 'horizontal');
          } else {
            const selFile =
              focusZone === 'files' && treeCursorEl?.classList.contains('mdv-file-item')
                ? treeCursorEl.getAttribute('data-file-path')
                : null;
            await splitMarkdownPane(focusedMdPaneId, 'horizontal', selFile);
          }
          return;
        }
        if (!e.shiftKey && (e.code === 'KeyW' || e.key?.toLowerCase() === 'w')) {
          e.preventDefault();
          e.stopPropagation();
          if (focusZone === 'terminal' && focusedTermPaneId) {
            const curTerm = termPanes.get(focusedTermPaneId);
            if (curTerm && !curTerm.isHidden) {
              closeTerminalPane(curTerm.id);
            }
          }
          return;
        }
      }
      if (!isMacPlatform && e.altKey && e.shiftKey && !e.ctrlKey && !e.metaKey) {
        // Alt+Shift+H/J/K/L => mover el panel enfocado izquierda / abajo / arriba / derecha
        const moveDirByCode = { KeyH: 'left', KeyJ: 'down', KeyK: 'up', KeyL: 'right' };
        if (moveDirByCode[e.code]) {
          e.preventDefault();
          e.stopPropagation();
          resetVimPending();
          moveFocusedPane(moveDirByCode[e.code]);
          return;
        }
        if (e.code === 'KeyR') {
          e.preventDefault();
          e.stopPropagation();
          splitTerminalPane(focusedTermPaneId, 'vertical');
          return;
        }
        if (e.code === 'KeyD') {
          e.preventDefault();
          e.stopPropagation();
          splitTerminalPane(focusedTermPaneId, 'horizontal');
          return;
        }
        if (e.code === 'KeyW') {
          e.preventDefault();
          e.stopPropagation();
          if (focusZone === 'terminal' && focusedTermPaneId) closeTerminalPane(focusedTermPaneId);
          else if (focusedMdPaneId) closeMarkdownPane(focusedMdPaneId);
          return;
        }
        if (e.code === 'ArrowLeft' || e.code === 'ArrowRight') {
          e.preventDefault();
          e.stopPropagation();
          const curIdx = Math.max(0, SIDE_TABS.indexOf(activeSideTab));
          const delta = e.code === 'ArrowRight' ? 1 : -1;
          const nextTab = SIDE_TABS[(curIdx + delta + SIDE_TABS.length) % SIDE_TABS.length];
          switchSideTab(nextTab, { focusTab: true });
          return;
        }
      }

      // 2. Quick Side Panel Tab & Visibility Shortcuts (Alt+1..3 = Tabs, Alt+M = buscador Markdown, Alt+B = Toggle Side Panel, Alt+[ / Alt+] = Workspace Tabs)
      if (!isMacPlatform && e.altKey && !e.ctrlKey && !e.shiftKey && !e.metaKey && !isAltGraph) {
        if (e.code === 'BracketLeft' || e.code === 'BracketRight') {
          e.preventDefault();
          e.stopPropagation();
          resetVimPending();
          cycleWorkspaceTab(e.code === 'BracketRight' ? 1 : -1);
          return;
        }
        if (e.code === 'KeyT') {
          // Alt+T => nueva terminal; se abre abajo o al lado según dónde haya más espacio
          e.preventDefault();
          e.stopPropagation();
          splitTerminalPane(focusedTermPaneId, null);
          return;
        }
        if (e.code === 'KeyM') {
          e.preventDefault();
          e.stopPropagation();
          openMarkdownQuickPicker();
          return;
        }
        if (e.code === 'Digit1') {
          e.preventDefault();
          e.stopPropagation();
          switchSideTab('clickup', { focusTab: true });
          return;
        }
        if (e.code === 'Digit2') {
          e.preventDefault();
          e.stopPropagation();
          switchSideTab('calendar', { focusTab: true });
          return;
        }
        if (e.code === 'Digit3') {
          e.preventDefault();
          e.stopPropagation();
          switchSideTab('mail', { focusTab: true });
          return;
        }
        if (e.code === 'Digit4') {
          e.preventDefault();
          e.stopPropagation();
          switchSideTab('github', { focusTab: true });
          return;
        }
        if (e.code === 'KeyB') {
          e.preventDefault();
          e.stopPropagation();
          toggleSideZone(true);
          return;
        }
      }

      // 3. Spatial Alt + Flechas across [Terminales] <-> [Pestañas: Markdown / Clickup] (Windows / Linux)
      if (
        !isMacPlatform &&
        e.altKey &&
        !e.ctrlKey &&
        !e.shiftKey &&
        !e.metaKey &&
        !isAltGraph &&
        ['ArrowLeft', 'ArrowDown', 'ArrowUp', 'ArrowRight'].includes(e.code)
      ) {
        e.preventDefault();
        e.stopPropagation();
        resetVimPending();
        const dirMap = {
          ArrowLeft: 'left',
          ArrowRight: 'right',
          ArrowDown: 'down',
          ArrowUp: 'up'
        };
        handleSpatialFocusNavigation(dirMap[e.code]);
        return;
      }

      // Inside Terminal or Input, pass all normal keys straight to shell/input
      if (inInput || focusZone === 'terminal') {
        if (inInput && e.key === 'Escape') {
          e.target.blur();
        }
        return;
      }

      if (focusZone === 'clickup') {
        if (e.key === 'Escape') {
          if (modalEl && !modalEl.hidden) {
            modalEl.hidden = true;
          } else {
            setFocusZone('terminal', focusedTermPaneId);
          }
          return;
        }
        if (e.ctrlKey || e.metaKey || e.altKey) return;
        switch (e.key) {
          case 'j':
          case 'ArrowDown':
            e.preventDefault();
            moveClickUpSelection(1);
            return;
          case 'k':
          case 'ArrowUp':
            e.preventDefault();
            moveClickUpSelection(-1);
            return;
          case 'h':
          case 'ArrowLeft':
            e.preventDefault();
            cycleClickUpAssigneeTab(-1);
            return;
          case 'l':
          case 'ArrowRight':
            e.preventDefault();
            cycleClickUpAssigneeTab(1);
            return;
          case 'g':
            e.preventDefault();
            toggleClickUpGroupBy();
            return;
          case 'Enter':
          case ' ':
            e.preventDefault();
            toggleSelectedClickUpTaskTerminal();
            return;
          case 'o':
            e.preventDefault();
            openSelectedClickUpTask();
            return;
          case '/':
            e.preventDefault();
            cuSearchInput?.focus();
            cuSearchInput?.select();
            return;
          case 'r':
            e.preventDefault();
            loadClickUpTasks({ reset: true, refreshMeta: true });
            return;
          case '?':
            e.preventDefault();
            toggleHelpModal();
            return;
          case 'q':
            e.preventDefault();
            setFocusZone('terminal', focusedTermPaneId);
            return;
        }
        return;
      }

      if (focusZone === 'github') {
        if (e.key === 'Escape') {
          if (modalEl && !modalEl.hidden) {
            modalEl.hidden = true;
          } else {
            setFocusZone('terminal', focusedTermPaneId);
          }
          return;
        }
        if (e.ctrlKey || e.metaKey || e.altKey) return;
        switch (e.key) {
          case 'j':
          case 'ArrowDown':
            e.preventDefault();
            moveGitHubSelection(1);
            return;
          case 'k':
          case 'ArrowUp':
            e.preventDefault();
            moveGitHubSelection(-1);
            return;
          case 'h':
          case 'ArrowLeft':
            e.preventDefault();
            cycleGitHubAuthorTab(-1);
            return;
          case 'l':
          case 'ArrowRight':
            e.preventDefault();
            cycleGitHubAuthorTab(1);
            return;
          case 'g':
            e.preventDefault();
            cycleGitHubPrFilter();
            return;
          case 'Enter':
          case ' ':
            e.preventDefault();
            toggleSelectedGitHubBranchTerminal();
            return;
          case 'o':
            e.preventDefault();
            openSelectedGitHubBranchExternal();
            return;
          case '/':
            e.preventDefault();
            ghSearchInput?.focus();
            ghSearchInput?.select();
            return;
          case 'r':
            e.preventDefault();
            loadGitHubOverview({ refresh: true, silent: false });
            return;
          case '?':
            e.preventDefault();
            toggleHelpModal();
            return;
          case 'q':
            e.preventDefault();
            setFocusZone('terminal', focusedTermPaneId);
            return;
        }
        return;
      }

      if (focusZone === 'calendar' || focusZone === 'mail') {
        const isCal = focusZone === 'calendar';
        if (e.key === 'Escape') {
          if (modalEl && !modalEl.hidden) {
            modalEl.hidden = true;
          } else {
            setFocusZone('terminal', focusedTermPaneId);
          }
          return;
        }
        if (e.ctrlKey || e.metaKey || e.altKey) return;
        switch (e.key) {
          case 'j':
          case 'ArrowDown':
            e.preventDefault();
            if (isCal) moveGoogleCalendarSelection(1);
            else moveGmailSelection(1);
            return;
          case 'k':
          case 'ArrowUp':
            e.preventDefault();
            if (isCal) moveGoogleCalendarSelection(-1);
            else moveGmailSelection(-1);
            return;
          case 'Enter':
          case ' ':
            e.preventDefault();
            if (isCal) openSelectedGoogleCalendarDialog();
            else openSelectedGmailDialog();
            return;
          case 'c':
            e.preventDefault();
            if (isCal) toggleSelectedGoogleCalendarTerminal();
            else toggleSelectedGmailTerminal();
            return;
          case 'o':
            e.preventDefault();
            if (isCal) openSelectedGoogleCalendarEvent();
            else openSelectedGmailMessage();
            return;
          case '/':
            e.preventDefault();
            if (isCal) {
              gcalSearchInput?.focus();
              gcalSearchInput?.select();
            } else {
              gmailSearchInput?.focus();
              gmailSearchInput?.select();
            }
            return;
          case 'r':
            e.preventDefault();
            if (isCal) loadGoogleCalendarEvents({ silent: false });
            else loadGmailMessages({ reset: true, refresh: true });
            return;
          case '?':
            e.preventDefault();
            toggleHelpModal();
            return;
          case 'q':
            e.preventDefault();
            setFocusZone('terminal', focusedTermPaneId);
            return;
        }
        return;
      }

      const pane = activeMdPane();

      if (e.key === 'Escape') {
        resetVimPending();
        if (modalEl && !modalEl.hidden) {
          modalEl.hidden = true;
          return;
        }
        if (searchBarEl && !searchBarEl.hidden) {
          closeSearchBar(true);
          return;
        }
        if (focusZone === 'files') {
          setFocusZone('markdown', focusedMdPaneId);
          return;
        }
        if (searchHits.length > 0) {
          clearSearchHighlights();
          showToast('Búsqueda limpia');
        }
        return;
      }

      if (pendingPrefix === '␣') {
        resetVimPending();
        e.preventDefault();
        const k = e.key;
        if (k === 'v' || k === '|') await splitMarkdownPane(focusedMdPaneId, 'vertical');
        else if (k === 's' || k === '-') await splitMarkdownPane(focusedMdPaneId, 'horizontal');
        else if (k === 't') splitTerminalPane(focusedTermPaneId, 'vertical');
        else if (k === 'T') splitTerminalPane(focusedTermPaneId, 'horizontal');
        else if (k === 'h') handleSpatialFocusNavigation('left');
        else if (k === 'l') handleSpatialFocusNavigation('right');
        else if (k === 'k') handleSpatialFocusNavigation('up');
        else if (k === 'j') handleSpatialFocusNavigation('down');
        else if (k === '=') {
          equalizeTree(mdRootTree);
          equalizeTree(termRootTree);
          fitAllTerminals();
          showToast('Splits igualados 50 / 50');
        } else if (k === 'y') {
          toggleSyncScroll();
        } else if (k === 'q' || k === 'c') {
          if (focusedMdPaneId) closeMarkdownPane(focusedMdPaneId);
        }
        return;
      }

      if (e.ctrlKey && !e.altKey && !e.metaKey) {
        if (e.key === 'p') {
          e.preventDefault();
          openMarkdownQuickPicker();
          return;
        }
        if (focusZone === 'markdown' && pane) {
          const scroller = pane.scroller;
          if (e.key === 'd') {
            e.preventDefault();
            scroller.scrollBy({ top: scroller.clientHeight * 0.5, behavior: 'auto' });
          } else if (e.key === 'u') {
            e.preventDefault();
            scroller.scrollBy({ top: -scroller.clientHeight * 0.5, behavior: 'auto' });
          } else if (e.key === 'f') {
            e.preventDefault();
            scroller.scrollBy({ top: scroller.clientHeight * 0.88, behavior: 'auto' });
          } else if (e.key === 'b') {
            e.preventDefault();
            scroller.scrollBy({ top: -scroller.clientHeight * 0.88, behavior: 'auto' });
          }
        }
        return;
      }

      if (e.metaKey || e.altKey) return;

      if (/^[1-9]$/.test(e.key) || (e.key === '0' && countPrefix.length > 0)) {
        if (!pendingPrefix) {
          setPending('', countPrefix + e.key);
          return;
        }
      }

      const count = Math.max(1, Number(countPrefix || 1));

      // FILE BROWSER VIM MODE
      if (focusZone === 'files') {
        if (pendingPrefix === 'g') {
          resetVimPending();
          if (e.key === 'g') {
            e.preventDefault();
            const items = getNavigableTreeItems();
            if (items.length) setTreeCursor(items[0]);
          }
          return;
        }
        if (e.key === 'g') {
          e.preventDefault();
          setPending('g', countPrefix);
          return;
        }
        if (e.key === ' ') {
          e.preventDefault();
          setPending('␣', '');
          return;
        }

        resetVimPending();
        switch (e.key) {
          case 'j':
          case 'ArrowDown':
            e.preventDefault();
            moveTreeCursor(count);
            return;
          case 'k':
          case 'ArrowUp':
            e.preventDefault();
            moveTreeCursor(-count);
            return;
          case 'G': {
            e.preventDefault();
            const items = getNavigableTreeItems();
            if (items.length) setTreeCursor(items[items.length - 1]);
            return;
          }
          case 'o':
          case 'Enter':
            e.preventDefault();
            await activateTreeCursorItem({ stayInFiles: false });
            return;
          case 'r':
            e.preventDefault();
            await refreshMarkdownList({ announce: true });
            return;
          case 'O':
            e.preventDefault();
            await activateTreeCursorItem({ stayInFiles: true });
            return;
          case 'v':
            e.preventDefault();
            await activateTreeCursorItem({ openInSplit: true });
            return;
          case 'l':
          case 'ArrowRight':
            e.preventDefault();
            if (treeCursorEl?.classList.contains('mdv-folder-summary')) {
              const det = treeCursorEl.closest('details.mdv-folder-details');
              if (det && !det.open) {
                det.open = true;
                if (det.getAttribute('data-loaded') !== '1') {
                  await ensureFolderLoaded(det);
                }
              } else {
                moveTreeCursor(1);
              }
            } else {
              await activateTreeCursorItem({ stayInFiles: false });
            }
            return;
          case 'h':
          case 'ArrowLeft':
            e.preventDefault();
            if (treeCursorEl?.classList.contains('mdv-folder-summary')) {
              const det = treeCursorEl.closest('details.mdv-folder-details');
              if (det && det.open) {
                det.open = false;
                return;
              }
            }
            {
              const ownLi = treeCursorEl?.closest('li');
              const parentDet = ownLi?.parentElement?.closest('details.mdv-folder-details');
              const parentSum = parentDet?.querySelector(':scope > summary.mdv-folder-summary');
              if (parentSum) setTreeCursor(parentSum);
            }
            return;
          case '/':
          case 'f':
            e.preventDefault();
            fileFilterEl?.focus();
            fileFilterEl?.select();
            return;
          case 'e':
            e.preventDefault();
            toggleFilesPanel();
            return;
          case '?':
            e.preventDefault();
            toggleHelpModal();
            return;
          case 'q':
            e.preventDefault();
            setFocusZone('markdown', focusedMdPaneId);
            return;
        }
        return;
      }

      // MARKDOWN PANE VIM MODE
      if (!pane) return;
      const scroller = pane.scroller;

      const visMdsInTab = visibleMdPanes();
      if (e.key === 'Tab' && visMdsInTab.length > 1) {
        e.preventDefault();
        const ids = visMdsInTab.map((m) => m.id);
        const nextId = ids[(ids.indexOf(pane.id) + 1) % ids.length];
        setFocusZone('markdown', nextId);
        return;
      }

      if (pendingPrefix === 'g') {
        resetVimPending();
        if (e.key === 'g') {
          e.preventDefault();
          scroller.scrollTo({ top: 0, behavior: 'smooth' });
        }
        return;
      }

      if (pendingPrefix === ']') {
        resetVimPending();
        if (e.key === ']') {
          e.preventDefault();
          jumpSection(1);
        } else if (e.key === 'f') {
          e.preventDefault();
          switchSiblingFile(1);
        }
        return;
      }

      if (pendingPrefix === '[') {
        resetVimPending();
        if (e.key === '[') {
          e.preventDefault();
          jumpSection(-1);
        } else if (e.key === 'f') {
          e.preventDefault();
          switchSiblingFile(-1);
        }
        return;
      }

      if (pendingPrefix === 'z') {
        resetVimPending();
        if (e.key === 'z') {
          e.preventDefault();
          const scrollerTop = scroller.getBoundingClientRect().top;
          const activeH =
            pane.headings.find((h) => h.getBoundingClientRect().top >= scrollerTop - 20) || pane.headings[0];
          activeH?.scrollIntoView({ block: 'center', behavior: 'smooth' });
        } else if (e.key === 'R' || e.key === 'o') {
          e.preventDefault();
          pane.article.querySelectorAll('details').forEach((d) => (d.open = true));
          showToast('Desplegables abiertos');
        } else if (e.key === 'M' || e.key === 'c') {
          e.preventDefault();
          pane.article.querySelectorAll('details').forEach((d) => (d.open = false));
          showToast('Desplegables cerrados');
        } else if (e.key === 'a') {
          e.preventDefault();
          const all = Array.from(pane.article.querySelectorAll('details'));
          const shouldOpen = all.some((d) => !d.open);
          all.forEach((d) => (d.open = shouldOpen));
        }
        return;
      }

      if (pendingPrefix === 'y') {
        resetVimPending();
        if (e.key === 'y') {
          e.preventDefault();
          await navigator.clipboard.writeText(pane.filePath);
          showToast('Ruta copiada');
        } else if (e.key === 'c') {
          e.preventDefault();
          const scrollerRect = scroller.getBoundingClientRect();
          const cards = Array.from(pane.article.querySelectorAll('.mdv-code-card pre code'));
          const visible = cards.find((c) => {
            const r = c.getBoundingClientRect();
            return r.bottom > scrollerRect.top + 10 && r.top < scrollerRect.bottom;
          });
          if (visible) {
            await navigator.clipboard.writeText(visible.textContent || '');
            showToast('Código copiado');
          }
        }
        return;
      }

      if (['g', '[', ']', 'z', 'y'].includes(e.key)) {
        e.preventDefault();
        setPending(e.key, countPrefix);
        return;
      }
      if (e.key === ' ') {
        e.preventDefault();
        setPending('␣', '');
        return;
      }

      resetVimPending();

      switch (e.key) {
        case 'j':
          e.preventDefault();
          scroller.scrollBy({ top: 72 * count, behavior: 'auto' });
          break;
        case 'k':
          e.preventDefault();
          scroller.scrollBy({ top: -72 * count, behavior: 'auto' });
          break;
        case 'd':
          e.preventDefault();
          scroller.scrollBy({ top: scroller.clientHeight * 0.5 * count, behavior: 'auto' });
          break;
        case 'u':
          e.preventDefault();
          scroller.scrollBy({ top: -scroller.clientHeight * 0.5 * count, behavior: 'auto' });
          break;
        case 'f':
          e.preventDefault();
          scroller.scrollBy({ top: scroller.clientHeight * 0.88 * count, behavior: 'auto' });
          break;
        case 'b':
          e.preventDefault();
          scroller.scrollBy({ top: -scroller.clientHeight * 0.88 * count, behavior: 'auto' });
          break;
        case 'G':
          e.preventDefault();
          scroller.scrollTo({ top: scroller.scrollHeight, behavior: 'smooth' });
          break;
        case '}':
          e.preventDefault();
          jumpSection(1);
          break;
        case '{':
          e.preventDefault();
          jumpSection(-1);
          break;
        case 'V':
          e.preventDefault();
          await splitMarkdownPane(pane.id, 'vertical');
          break;
        case 'S':
          e.preventDefault();
          await splitMarkdownPane(pane.id, 'horizontal');
          break;
        case 'h': {
          const car = findVisibleCarouselInPane(pane);
          if (car) {
            e.preventDefault();
            car.prev();
          }
          break;
        }
        case 'l': {
          const car = findVisibleCarouselInPane(pane);
          if (car) {
            e.preventDefault();
            car.next();
          }
          break;
        }
        case '/':
          e.preventDefault();
          openSearchBar();
          break;
        case 'n':
          if (searchHits.length > 0) {
            e.preventDefault();
            focusSearchHit(activeHitIdx + 1);
          }
          break;
        case 'N':
          if (searchHits.length > 0) {
            e.preventDefault();
            focusSearchHit(activeHitIdx - 1);
          }
          break;
        case 't':
          e.preventDefault();
          toggleTocPanel();
          break;
        case 'e':
          e.preventDefault();
          toggleFilesPanel();
          break;
        case 'w':
          e.preventDefault();
          toggleWideMode();
          break;
        case 'c':
          e.preventDefault();
          cycleTheme();
          break;
        case '+':
        case '=':
          e.preventDefault();
          stepFontPt(1);
          break;
        case '-':
          e.preventDefault();
          stepFontPt(-1);
          break;
        case '0':
          e.preventDefault();
          applyFontPt(11, true);
          break;
        case 'r':
          e.preventDefault();
          if (pane.filePath) {
            await loadDocumentInPane(pane.id, pane.filePath, { preserveScroll: true, isLiveReload: true });
            showToast('Recargado');
          }
          break;
        case '?':
          e.preventDefault();
          toggleHelpModal();
          break;
        case 'q':
          e.preventDefault();
          closeMarkdownPane(pane.id);
          break;
      }
  }

  window.addEventListener(
    'keydown',
    (e) => {
      // Zero-Promise synchronous fast-path for terminal typing & Vim navigation
      if (
        focusZone === 'terminal' &&
        !e.altKey &&
        !e.ctrlKey &&
        !e.metaKey &&
        (!modalEl || modalEl.hidden) &&
        !activeOpenCombobox &&
        !isBrowserPickerOpen() &&
        !isSettingsMenuOpen() &&
        !isHomeMenuOpen() &&
        !isWslMenuOpen() &&
        !isIbxMenuOpen() &&
        !isTermMoreMenuOpen() &&
        !isCuSessionsMenuOpen() &&
        !isCuTagMenuOpen() &&
        !(e.getModifierState && e.getModifierState('AltGraph'))
      ) {
        return;
      }
      handleGlobalKeydownAsync(e);
    },
    { capture: true }
  );

  // =========================================================================
  // SCROLL-SPY, DOCUMENT LOADING & LIVE-RELOAD
  // =========================================================================
  function refreshHeadings(pane) {
    pane.headings = Array.from(pane.article.querySelectorAll('.mdv-heading[id]'));
  }

  function onMarkdownPaneScroll(pane) {
    const scroller = pane.scroller;
    const scrollTop = scroller.scrollTop;
    const maxScroll = scroller.scrollHeight - scroller.clientHeight;

    if (syncScroll && !isSyncingScroll && maxScroll > 0) {
      isSyncingScroll = true;
      for (const other of mdPanes.values()) {
        if (other.id === pane.id) continue;
        const otherMax = other.scroller.scrollHeight - other.scroller.clientHeight;
        if (otherMax > 0) {
          other.scroller.scrollTop = (scrollTop / maxScroll) * otherMax;
        }
      }
      requestAnimationFrame(() => {
        isSyncingScroll = false;
      });
    }

    if (pane.id !== focusedMdPaneId) return;

    if (focusZone === 'markdown' && vimPosEl) {
      if (maxScroll <= 4) vimPosEl.textContent = 'ALL';
      else if (scrollTop <= 4) vimPosEl.textContent = 'TOP';
      else if (scrollTop >= maxScroll - 4) vimPosEl.textContent = 'BOT';
      else vimPosEl.textContent = `${Math.round((scrollTop / maxScroll) * 100)}%`;
    }

    if (!pane.headings.length || !tocListEl) return;
    const scrollerTop = scroller.getBoundingClientRect().top;
    let activeId = pane.headings[0].id;
    for (const h of pane.headings) {
      if (h.getBoundingClientRect().top <= scrollerTop + 72) {
        activeId = h.id;
      } else {
        break;
      }
    }
    tocListEl.querySelectorAll('.mdv-toc-item').forEach((li) => {
      li.classList.toggle('is-active', li.getAttribute('data-toc-id') === activeId);
    });
  }

  function renderToc(toc) {
    if (!tocListEl) return;
    tocListEl.innerHTML = (toc || [])
      .map(
        (item) =>
          `<li class="mdv-toc-item mdv-toc-level-${item.level}" data-toc-id="${item.id}"><a href="#${item.id}">${item.text}</a></li>`
      )
      .join('');
  }

  function updateFileTreeMarkers({ revealActive = true } = {}) {
    if (!fileListEl) return;
    const cur = activeMdPane();
    const focusedPath = cur?.filePath || '';
    const openMdPaths = new Set(Array.from(mdPanes.values()).map((p) => p.filePath));
    let activeLi = null;

    fileListEl.querySelectorAll('.mdv-file-item').forEach((li) => {
      const p = li.getAttribute('data-file-path');
      const isCur = Boolean(focusedPath) && p === focusedPath;
      const isSec = !isCur && openMdPaths.has(p);
      li.classList.toggle('is-current', isCur);
      li.classList.toggle('is-secondary', isSec);
      if (isCur) activeLi = li;
    });

    if (revealActive && activeLi && focusZone !== 'files') {
      let parent = activeLi.parentElement;
      while (parent && parent !== fileListEl) {
        if (parent.matches('details.mdv-folder-details')) parent.open = true;
        parent = parent.parentElement;
      }
      activeLi.scrollIntoView({ block: 'nearest' });
    }
  }

  async function loadDocumentInPane(
    paneId,
    filePath,
    { pushState = false, hash = '', preserveScroll = false, isLiveReload = false } = {}
  ) {
    const pane = mdPanes.get(paneId);
    if (!pane) return false;

    const isSameFile = Boolean(filePath) && filePath === pane.filePath;
    const scrollBefore = pane.scroller.scrollTop;
    const openDetailsIndices =
      isSameFile || preserveScroll
        ? Array.from(pane.article.querySelectorAll('details')).map((d) => d.open)
        : null;

    const queryParam = filePath ? `file=${encodeURIComponent(filePath)}&` : '';
    const res = await fetch(`/api/doc?${queryParam}_t=${Date.now()}`, {
      cache: 'no-store'
    });
    if (!res.ok) return false;
    const data = await res.json();

    pane.filePath = data.filePath || '';
    pane.relPath = data.relPath || data.fileName || 'Sin .md';
    pane.toc = data.toc || [];
    pane.article.innerHTML = data.html;
    if (pane.titleEl) {
      pane.titleEl.textContent = mdDisplayName(pane.relPath);
      pane.titleEl.title = pane.filePath || pane.relPath;
    }

    if (openDetailsIndices) {
      pane.article.querySelectorAll('details').forEach((d, idx) => {
        if (idx < openDetailsIndices.length) d.open = openDetailsIndices[idx];
      });
    }

    if (totalFilesEl && typeof data.totalFiles === 'number') {
      totalFilesEl.textContent = String(data.totalFiles);
    }

    if (typeof data.treeHtml === 'string' && fileListEl && !treeSearchActive) {
      fileListEl.innerHTML = data.treeHtml;
    }

    initCarouselsForPane(pane);
    await renderMermaidDiagrams(pane.article);
    initHorizontalBlockScrollbars(pane.article);
    refreshHeadings(pane);

    if (pane.id === focusedMdPaneId) {
      if (fileNameEl) fileNameEl.textContent = mdDisplayName(pane.relPath);
      if (data.title || data.fileName) {
        document.title = `${data.title || data.fileName} — mdv`;
        postNativeWin(`title:${document.title}`);
      }
      renderToc(pane.toc);
      if (lastQuery) highlightQuery(lastQuery);
    }
    updateFileTreeMarkers();

    if (isLiveReload) flashReloadIndicator();

    if (pushState && pane.filePath) {
      history.pushState({ file: pane.filePath }, '', `/?file=${encodeURIComponent(pane.filePath)}${hash || ''}`);
    }
    if (hash) {
      pane.article.querySelector(`#${CSS.escape(hash.slice(1))}`)?.scrollIntoView();
    } else if (isSameFile || preserveScroll) {
      pane.scroller.scrollTop = scrollBefore;
    } else {
      pane.scroller.scrollTop = 0;
    }
    onMarkdownPaneScroll(pane);
    return true;
  }

  // =========================================================================
  // SUGERENCIA DE HOME: si existe ~/Fintree (o ~/fintree) y no hay Home guardado
  // =========================================================================
  let homeSuggestionEl = null;

  function closeHomeSuggestionDialog() {
    homeSuggestionEl?.remove();
    homeSuggestionEl = null;
    if (focusedTermPaneId) setFocusZone('terminal', focusedTermPaneId, false);
  }

  function showHomeSuggestionDialog(dirPath) {
    if (homeSuggestionEl || !dirPath) return;
    try {
      if (sessionStorage.getItem('mdv-home-suggest-later') === dirPath) return;
    } catch {}
    const shown = initCfg.homeSuggestionLabel || formatHomeDisplayPath(dirPath);
    const overlay = document.createElement('div');
    overlay.className = 'mdv-dlg-overlay';
    overlay.innerHTML = `
      <div class="mdv-dlg" role="dialog" aria-modal="true" aria-labelledby="mdv-home-sug-title">
        <h3 id="mdv-home-sug-title" class="mdv-dlg-title">¿Usar ${escapeHtmlText(shown)} como Home?</h3>
        <p class="mdv-dlg-text">
          Encontré la carpeta <code>${escapeHtmlText(shown)}</code> y todavía no tienes un Home guardado.
          Si la configuras como Home, mdv abrirá ahí tus terminales y buscará tus <code>.md</code> en ella cada vez que lo inicies.
        </p>
        <p class="mdv-dlg-note">Puedes cambiarlo después desde el menú de Home (arriba a la izquierda).</p>
        <div class="mdv-dlg-actions">
          <button type="button" class="mdv-cu-primary-btn" data-hs-action="accept">Configurar como Home</button>
          <button type="button" class="mdv-pane-btn" data-hs-action="later">Ahora no</button>
          <button type="button" class="mdv-pane-btn" data-hs-action="never">No volver a preguntar</button>
        </div>
      </div>`;
    document.body.appendChild(overlay);
    homeSuggestionEl = overlay;
    const accept = overlay.querySelector('[data-hs-action="accept"]');

    const later = () => {
      try {
        sessionStorage.setItem('mdv-home-suggest-later', dirPath);
      } catch {}
      closeHomeSuggestionDialog();
    };
    overlay.addEventListener('click', async (e) => {
      const act = e.target.closest('[data-hs-action]')?.getAttribute('data-hs-action');
      if (!act) {
        if (e.target === overlay) later();
        return;
      }
      if (act === 'accept') {
        accept.disabled = true;
        closeHomeSuggestionDialog();
        await setWorkspaceHome(dirPath);
      } else if (act === 'never') {
        fetch('/api/home-suggestion/dismiss', { method: 'POST' }).catch(() => {});
        closeHomeSuggestionDialog();
        showToast('Listo, no volveré a preguntar');
      } else {
        later();
      }
    });
    overlay.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Escape') {
        e.preventDefault();
        later();
      }
    });
    accept.focus();
  }

  // =========================================================================
  // CLAUDE TOCÓ UN .md: chip en la cabecera de la terminal + buscador rápido (Alt+M)
  // =========================================================================
  const mdTouched = []; // {path, action, ts}  (más reciente primero, máx. 5)
  const MD_CHIP_TTL_MS = 10 * 60 * 1000;

  // Archivos fuera del workspace llegan con ruta absoluta: se muestra solo el nombre.
  function mdDisplayName(relPath) {
    const r = String(relPath || '');
    return /^([\\/]|[a-zA-Z]:)/.test(r) ? mdBaseName(r) : r;
  }

  function mdBaseName(p) {
    return String(p || '').split(/[\\/]/).filter(Boolean).pop() || String(p || '');
  }

  function recordMdTouched(ev) {
    const idx = mdTouched.findIndex((x) => x.path === ev.path);
    if (idx >= 0) {
      const prev = mdTouched[idx];
      const keepAction = prev.action !== 'read' && ev.action === 'read' ? prev.action : ev.action;
      mdTouched.splice(idx, 1);
      mdTouched.unshift({ path: ev.path, action: keepAction, ts: Math.max(prev.ts, ev.ts) });
    } else {
      mdTouched.unshift({ path: ev.path, action: ev.action, ts: ev.ts });
    }
    mdTouched.sort((a, b) => b.ts - a.ts);
    mdTouched.length = Math.min(mdTouched.length, 5);
  }

  function syncPaneMdChip(pane) {
    const chip = pane?.mdChipEl;
    if (!chip) return;
    const items = pane.mdAct?.items || [];
    const now = Date.now();
    const fresh = items.filter((it) => now - it.ts < MD_CHIP_TTL_MS && !it.opened);
    const pick = fresh.find((it) => it.action !== 'read') || fresh[0];
    if (!pick) {
      chip.hidden = true;
      chip.removeAttribute('data-md-path');
      return;
    }
    const verb = pick.action === 'read' ? 'leído' : pick.action === 'write' ? 'creado' : 'editado';
    chip.textContent = `MD ${mdBaseName(pick.path)} · ${verb}`;
    chip.title = `Claude ${verb === 'leído' ? 'leyó' : verb === 'creado' ? 'creó' : 'editó'} ${pick.path} — clic para abrirlo junto a esta terminal`;
    chip.classList.toggle('is-read', pick.action === 'read');
    chip.setAttribute('data-md-path', pick.path);
    chip.hidden = false;
  }

  let mdActivityTimer = null;
  async function pollMdActivity(pane) {
    const st = pane.mdAct || (pane.mdAct = { file: '', cursor: null, items: [], nextAt: 0, backoff: 2000, busy: false, firstSeen: 0 });
    const cwd = pane.liveCwd || pane.localCwd || pane.cwd || '';
    if (!cwd || pane.instabox || st.busy) return;
    st.busy = true;
    try {
      if (!st.firstSeen) st.firstSeen = Date.now() - 30000;
      const res = await fetch('/api/claude/md-activity', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          cwd,
          wslDistro: pane.wslDistro || undefined,
          sessionId: pane.resumedClaudeSessionId || undefined,
          excludeSessionIds: pane.resumedClaudeSessionId
            ? undefined
            : collectClaimedClaudeSessionIds({ excludePane: pane }),
          sinceMs: pane.claudeWatchSince || st.firstSeen,
          file: st.file || undefined,
          cursor: st.file ? st.cursor : undefined
        })
      });
      if (!res.ok) throw new Error('md-activity');
      const data = await res.json();
      if (data.file) {
        st.file = data.file;
        st.cursor = data.cursor;
        if (!pane.resumedClaudeSessionId && (pane.claudeActive || pane.claudeState !== 'none')) {
          const sidM = String(data.file).match(
            /([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})\.jsonl$/i
          );
          if (sidM && !isClaudeSessionIdClaimedByOtherPane(pane, sidM[1])) {
            pane.resumedClaudeSessionId = sidM[1];
            scheduleSaveWorkspaceState();
          }
        }
      }
      const events = Array.isArray(data.events) ? data.events : [];
      for (const ev of events) {
        if (!ev?.path) continue;
        const existing = st.items.find((it) => it.path === ev.path);
        const notable = ev.action !== 'read' && (!existing || existing.action === 'read' || ev.tsMs > existing.ts);
        if (existing) {
          if (existing.action === 'read' || ev.action !== 'read') existing.action = ev.action;
          existing.ts = Math.max(existing.ts, ev.tsMs);
          existing.opened = false;
        } else {
          st.items.unshift({ path: ev.path, action: ev.action, ts: ev.tsMs, opened: false });
        }
        recordMdTouched({ path: ev.path, action: ev.action, ts: ev.tsMs });
        if (notable && Date.now() - ev.tsMs < 20000 && !workspaceRestoring) {
          showGoogleNotification({
            kind: 'md',
            title: `${mdBaseName(ev.path)} · ${ev.action === 'write' ? 'creado' : 'editado'} por Claude`,
            body: ev.path,
            ttlMs: 12000,
            actions: [
              {
                label: 'Abrir',
                primary: true,
                run: () => openMarkdownBeside(pane.id, ev.path)
              }
            ]
          });
        }
      }
      st.items.sort((a, b) => b.ts - a.ts);
      st.items.length = Math.min(st.items.length, 5);
      st.backoff = events.length ? 2000 : Math.min(6000, Math.round(st.backoff * 1.5));
    } catch {
      st.backoff = 6000;
    } finally {
      st.busy = false;
      st.nextAt = Date.now() + st.backoff;
      syncPaneMdChip(pane);
    }
  }

  function startMdActivityPolling() {
    if (mdActivityTimer) return;
    mdActivityTimer = setInterval(() => {
      if (document.hidden) return;
      const now = Date.now();
      for (const pane of termPanes.values()) {
        if (pane.isHidden) continue;
        if (pane.claudeState !== 'none') {
          if (!pane.mdAct || now >= pane.mdAct.nextAt) pollMdActivity(pane);
        } else if (pane.mdAct) {
          syncPaneMdChip(pane);
        }
      }
    }, 1000);
  }

  // ---- Buscador rápido de Markdown (Alt+M · ⌘O · Ctrl+P fuera de la terminal) ----
  let mdQuickPickerEl = null;

  function closeMarkdownQuickPicker({ restoreFocus = true } = {}) {
    if (!mdQuickPickerEl) return;
    mdQuickPickerEl.remove();
    mdQuickPickerEl = null;
    if (restoreFocus) {
      if (focusZone === 'markdown' && focusedMdPaneId) setFocusZone('markdown', focusedMdPaneId, false);
      else if (focusedTermPaneId) setFocusZone('terminal', focusedTermPaneId, false);
    }
  }

  function openMarkdownQuickPicker() {
    if (mdQuickPickerEl) {
      mdQuickPickerEl.querySelector('input')?.focus();
      return;
    }
    const overlay = document.createElement('div');
    overlay.className = 'mdv-qp-overlay';
    overlay.innerHTML = `
      <div class="mdv-qp" role="dialog" aria-label="Abrir Markdown">
        <input class="mdv-qp-input" type="text" placeholder="Buscar archivo .md del workspace…" autocomplete="off" spellcheck="false" />
        <div class="mdv-qp-modes">
          <button type="button" class="mdv-qp-mode is-active" data-qp-mode="search">Buscar</button>
          <button type="button" class="mdv-qp-mode" data-qp-mode="explore">Explorar</button>
          <span class="mdv-qp-modes-hint"><kbd class="mdv-kbd">Tab</kbd> cambia de modo</span>
        </div>
        <div class="mdv-qp-crumb" hidden></div>
        <div class="mdv-qp-list" role="listbox"></div>
        <div class="mdv-qp-hint"></div>
      </div>`;
    document.body.appendChild(overlay);
    mdQuickPickerEl = overlay;
    const input = overlay.querySelector('input');
    const listEl = overlay.querySelector('.mdv-qp-list');
    const crumbEl = overlay.querySelector('.mdv-qp-crumb');
    const hintEl = overlay.querySelector('.mdv-qp-hint');

    let mode = 'search';
    let entries = [];
    let sel = 0;
    let ctrl = null;
    let debounce = 0;
    let roots = null; // [{id,label,path}]
    // Índice plano de .md del Home (se pide una vez) + búsqueda fuzzy en el cliente con fzf.
    // index: null = cargando · false = no disponible (se usa /api/tree-search) · {items, fzf, truncated}
    let index = null;
    const fzfLib = window.fzf;
    // Estado del explorador: ex.root === null -> lista de raíces
    const ex = { root: null, dirPath: '', rootPath: '', items: [], rel: '' };

    const KBD = (k) => `<kbd class="mdv-kbd">${k}</kbd>`;
    const indexInfo = () =>
      index && index.items
        ? ` · ${index.items.length}${index.truncated ? '+' : ''} archivos${index.tookMs >= 150 ? ` (índice en ${index.tookMs} ms)` : ''}`
        : index === null
          ? ' · indexando…'
          : '';
    const hintFor = () =>
      mode === 'search'
        ? `${KBD('↑↓')} o ${KBD('Ctrl+J/K')} navegar · ${KBD('Enter')} abrir · ${KBD('Shift+Enter')} en panel nuevo · ${KBD('Tab')} explorar · ${KBD('Esc')} cerrar${indexInfo()}`
        : `${KBD('↑↓')} o ${KBD('Ctrl+J/K')} navegar · ${KBD('Enter')} entrar/abrir · ${KBD('←')} o ${KBD('⌫')} subir · ${KBD('Tab')} buscar · ${KBD('Esc')} cerrar`;

    const mdBadgeFor = (action) => (action === 'read' ? 'leído' : action === 'write' ? 'creado' : 'editado');

    const touchedEntries = () =>
      mdTouched.map((t) => ({
        section: 'Tocados por Claude',
        kind: 'file',
        path: t.path,
        label: mdBaseName(t.path),
        badge: mdBadgeFor(t.action)
      }));

    const parseListing = (html) => {
      const doc = new DOMParser().parseFromString(`<ul>${html || ''}</ul>`, 'text/html');
      const dirs = [];
      const files = [];
      doc.querySelectorAll('li').forEach((li) => {
        if (li.classList.contains('mdv-tree-dir')) {
          const full = li.getAttribute('data-dir-full') || '';
          const name = li.querySelector('summary .mdv-folder-path')?.textContent || '';
          dirs.push({
            section: 'Carpetas',
            kind: 'dir',
            path: full,
            label: (name.trim() || full.split(/[\\/]/).filter(Boolean).pop() || full)
          });
        } else if (li.classList.contains('mdv-file-item')) {
          files.push({
            section: 'Archivos .md',
            kind: 'file',
            path: li.getAttribute('data-file-path') || '',
            label: (li.querySelector('a')?.getAttribute('title') || li.getAttribute('data-rel-path') || '').replace(/\s*\(Alt\+Clic.*$/, '')
          });
        }
      });
      const byName = (a, b) => a.label.localeCompare(b.label, undefined, { sensitivity: 'base' });
      return [...dirs.sort(byName), ...files.sort(byName)].filter((e) => e.path);
    };

    const fetchJson = async (url) => {
      const res = await fetch(url, { cache: 'no-store' });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) throw new Error(data.error || 'Error');
      return data;
    };

    const rootEntries = () =>
      (roots || []).map((r) => ({ section: 'Explorar', kind: 'root', rootId: r.id, path: r.path, label: r.label }));

    const loadRoots = async () => {
      if (roots) return roots;
      try {
        roots = (await fetchJson('/api/md-browse')).roots || [];
      } catch {
        roots = [];
      }
      return roots;
    };

    const renderCrumb = () => {
      crumbEl.innerHTML = '';
      crumbEl.hidden = mode !== 'explore';
      if (mode !== 'explore') return;
      const add = (label, go) => {
        if (crumbEl.childNodes.length) {
          const sep = document.createElement('span');
          sep.className = 'mdv-qp-crumb-sep';
          sep.textContent = '/';
          crumbEl.appendChild(sep);
        }
        const b = document.createElement(go ? 'button' : 'span');
        b.className = go ? 'mdv-qp-crumb-seg' : 'mdv-qp-crumb-seg is-current';
        b.textContent = label;
        if (go) {
          b.type = 'button';
          b.addEventListener('click', go);
        }
        crumbEl.appendChild(b);
      };
      add('Inicio', ex.root ? () => showRoots() : null);
      if (ex.root) {
        const parts = ex.rel ? ex.rel.split('/').filter(Boolean) : [];
        add(ex.rootLabel, parts.length ? () => loadDir(ex.root, ex.rootPath) : null);
        const sepChar = ex.rootPath.includes('\\') && !ex.rootPath.includes('/') ? '\\' : '/';
        parts.forEach((part, k) => {
          const abs = ex.rootPath.replace(/[\\/]+$/, '') + sepChar + parts.slice(0, k + 1).join(sepChar);
          add(part, k < parts.length - 1 ? () => loadDir(ex.root, abs) : null);
        });
      }
    };

    const filteredExplore = () => {
      const q = input.value.trim().toLowerCase();
      let base;
      if (!ex.root) base = rootEntries();
      else {
        base = ex.items.slice();
        base.unshift({ section: 'Navegación', kind: 'up', label: '.. (subir)' });
      }
      if (!q) return base;
      return base.filter((e) => e.kind === 'up' || e.label.toLowerCase().includes(q));
    };

    const render = () => {
      hintEl.innerHTML = hintFor();
      renderCrumb();
      listEl.innerHTML = '';
      if (!entries.length) {
        const empty = document.createElement('div');
        empty.className = 'mdv-qp-empty';
        empty.textContent =
          mode === 'explore'
            ? 'Esta carpeta no tiene .md ni subcarpetas con .md'
            : input.value.trim()
              ? 'Sin resultados'
              : 'Escribe para buscar un .md';
        listEl.appendChild(empty);
        return;
      }
      let lastSection = null;
      entries.forEach((en, i) => {
        if (en.section !== lastSection) {
          lastSection = en.section;
          const h = document.createElement('div');
          h.className = 'mdv-qp-section';
          h.textContent = en.section;
          listEl.appendChild(h);
        }
        const row = document.createElement('div');
        row.className = `mdv-qp-item is-${en.kind}${i === sel ? ' is-selected' : ''}`;
        row.setAttribute('role', 'option');
        const name = document.createElement('span');
        name.className = 'mdv-qp-name';
        if (en.positions && en.positions.size) {
          // Resalta las letras que coincidieron con la búsqueda fuzzy
          let run = '';
          let runHit = false;
          const flush = () => {
            if (!run) return;
            if (runHit) {
              const m = document.createElement('mark');
              m.className = 'mdv-qp-hit';
              m.textContent = run;
              name.appendChild(m);
            } else {
              name.appendChild(document.createTextNode(run));
            }
            run = '';
          };
          Array.from(en.label).forEach((ch, k) => {
            const hit = en.positions.has(k);
            if (hit !== runHit) {
              flush();
              runHit = hit;
            }
            run += ch;
          });
          flush();
        } else {
          name.textContent = en.kind === 'dir' || en.kind === 'root' ? `▸ ${en.label}${en.kind === 'dir' ? '/' : ''}` : en.label;
        }
        row.appendChild(name);
        if (en.badge) {
          const b = document.createElement('span');
          b.className = 'mdv-qp-badge';
          b.textContent = en.badge;
          row.appendChild(b);
        }
        row.title = en.path || '';
        row.addEventListener('mousemove', () => {
          if (sel !== i) {
            sel = i;
            listEl.querySelectorAll('.mdv-qp-item').forEach((el, k) => el.classList.toggle('is-selected', k === i));
          }
        });
        row.addEventListener('click', () => choose(i));
        listEl.appendChild(row);
      });
      listEl.querySelector('.is-selected')?.scrollIntoView({ block: 'nearest' });
    };

    const refreshExplore = () => {
      entries = filteredExplore();
      sel = Math.min(sel, Math.max(0, entries.length - 1));
      render();
    };

    async function showRoots() {
      ex.root = null;
      ex.items = [];
      ex.rel = '';
      await loadRoots();
      sel = 0;
      input.value = '';
      refreshExplore();
    }

    async function loadDir(rootId, dir) {
      try {
        const data = await fetchJson(
          `/api/md-browse?root=${encodeURIComponent(rootId)}&dir=${encodeURIComponent(dir || '')}&_t=${Date.now()}`
        );
        ex.root = data.rootId;
        ex.rootLabel = data.rootLabel;
        ex.rootPath = data.rootPath;
        ex.dirPath = data.dirPath;
        ex.rel = data.relDir || '';
        ex.items = parseListing(data.html);
        sel = ex.items.length ? 1 : 0; // 0 = ".."
        input.value = '';
        refreshExplore();
      } catch (err) {
        showToast(`No se pudo abrir la carpeta (${err?.message || 'error'})`);
      }
    }

    async function goUp() {
      if (!ex.root) return;
      const parts = ex.rel ? ex.rel.split('/').filter(Boolean) : [];
      if (!parts.length) {
        await showRoots();
        return;
      }
      const sepChar = ex.rootPath.includes('\\') && !ex.rootPath.includes('/') ? '\\' : '/';
      const parentAbs =
        parts.length === 1
          ? ex.rootPath
          : ex.rootPath.replace(/[\\/]+$/, '') + sepChar + parts.slice(0, -1).join(sepChar);
      await loadDir(ex.root, parentAbs);
    }

    function choose(i) {
      const en = entries[i];
      if (!en) return;
      if (en.kind === 'up') {
        goUp();
        return;
      }
      if (en.kind === 'root') {
        setMode('explore', { skipLoad: true }).then(() => loadDir(en.rootId, en.path));
        return;
      }
      if (en.kind === 'dir') {
        loadDir(ex.root, en.path);
        return;
      }
      closeMarkdownQuickPicker({ restoreFocus: false });
      openMarkdownBeside(focusedTermPaneId, en.path);
    }

    // Carga única del índice; en cuanto está listo, relanza la búsqueda actual.
    const ensureIndex = async () => {
      try {
        if (!fzfLib?.Fzf) throw new Error('fzf no disponible');
        const res = await fetch('/api/md-files', { cache: 'no-store' });
        const data = await res.json();
        if (!data?.ok || !Array.isArray(data.files)) throw new Error('sin índice');
        const items = data.files;
        index = {
          items,
          truncated: Boolean(data.truncated),
          tookMs: Number(data.tookMs) || 0,
          fzf: new fzfLib.Fzf(items, {
            selector: (it) => it.r,
            limit: 60,
            casing: 'case-insensitive',
            normalize: true,
            // v1: 2–5 veces más rápido que v2 y suficiente para rutas de archivos
            fuzzy: 'v1',
            tiebreakers: [fzfLib.byLengthAsc]
          })
        };
      } catch {
        index = false;
      }
      if (mdQuickPickerEl === overlay && mode === 'search') search();
    };

    const fuzzyTouched = (q) => {
      const items = touchedEntries();
      if (!fzfLib?.Fzf || !items.length) return items.filter((t) => t.label.toLowerCase().includes(q.toLowerCase()));
      return new fzfLib.Fzf(items, { selector: (it) => it.label, casing: 'case-insensitive', limit: 5, fuzzy: 'v1' })
        .find(q)
        .map((r) => ({ ...r.item, positions: r.positions }));
    };

    const search = async () => {
      const q = input.value.trim();
      if (!q) {
        await loadRoots();
        entries = [...touchedEntries(), ...rootEntries()];
        sel = 0;
        render();
        return;
      }
      // Camino rápido: fuzzy sobre el índice en memoria (sin red, sin recorrer disco)
      if (index && index.fzf) {
        const touched = fuzzyTouched(q);
        const seen = new Set(touched.map((t) => t.path));
        const found = index.fzf
          .find(q)
          .filter((r) => !seen.has(r.item.p))
          .map((r) => ({
            section: 'Workspace',
            kind: 'file',
            path: r.item.p,
            label: r.item.r,
            positions: r.positions
          }));
        entries = [...touched, ...found];
        sel = 0;
        render();
        return;
      }
      if (index === null) {
        // Índice todavía cargando: se muestra el estado y se refresca solo al terminar
        entries = fuzzyTouched(q);
        sel = 0;
        render();
        return;
      }
      // Fallback (Home remoto o sin índice): búsqueda por substring en el servidor
      ctrl?.abort();
      ctrl = new AbortController();
      try {
        const res = await fetch(`/api/tree-search?q=${encodeURIComponent(q)}&_t=${Date.now()}`, {
          cache: 'no-store',
          signal: ctrl.signal
        });
        const data = await res.json();
        const doc = new DOMParser().parseFromString(`<ul>${data.html || ''}</ul>`, 'text/html');
        const found = Array.from(doc.querySelectorAll('li.mdv-file-item')).map((li) => ({
          section: 'Workspace',
          kind: 'file',
          path: li.getAttribute('data-file-path') || '',
          label: (li.querySelector('a')?.getAttribute('title') || li.getAttribute('data-rel-path') || '').replace(/\s*\(Alt\+Clic.*$/, '')
        }));
        const touched = touchedEntries().filter((t) => t.label.toLowerCase().includes(q.toLowerCase()));
        const seen = new Set(touched.map((t) => t.path));
        entries = [...touched, ...found.filter((f) => f.path && !seen.has(f.path))];
        sel = 0;
        render();
      } catch (err) {
        if (err?.name !== 'AbortError') {
          entries = [];
          render();
        }
      }
    };

    async function setMode(next, { skipLoad = false } = {}) {
      mode = next;
      overlay.querySelectorAll('[data-qp-mode]').forEach((b) =>
        b.classList.toggle('is-active', b.getAttribute('data-qp-mode') === next)
      );
      input.placeholder =
        next === 'explore' ? 'Filtrar esta carpeta…' : 'Buscar archivo .md del workspace…';
      input.value = '';
      sel = 0;
      if (next === 'explore') {
        if (!skipLoad) {
          await loadRoots();
          if (!ex.root) await showRoots();
          else refreshExplore();
        }
      } else {
        await search();
      }
      input.focus();
    }

    input.addEventListener('input', () => {
      clearTimeout(debounce);
      if (mode === 'explore') {
        sel = 0;
        refreshExplore();
      } else if (index && index.fzf) {
        search(); // fuzzy en memoria: instantáneo, sin debounce
      } else {
        debounce = setTimeout(search, index === false ? 120 : 0);
      }
    });
    input.addEventListener('keydown', (e) => {
      e.stopPropagation();
      if (e.key === 'Escape') {
        e.preventDefault();
        closeMarkdownQuickPicker();
      } else if (e.key === 'Tab') {
        e.preventDefault();
        setMode(mode === 'search' ? 'explore' : 'search');
      } else if (e.key === 'ArrowDown' || (e.ctrlKey && (e.key === 'n' || e.key === 'j'))) {
        e.preventDefault();
        if (entries.length) sel = (sel + 1) % entries.length;
        render();
      } else if (e.key === 'ArrowUp' || (e.ctrlKey && (e.key === 'p' || e.key === 'k'))) {
        e.preventDefault();
        if (entries.length) sel = (sel - 1 + entries.length) % entries.length;
        render();
      } else if (e.key === 'Enter') {
        e.preventDefault();
        choose(sel);
      } else if (mode === 'explore' && !input.value && (e.key === 'ArrowLeft' || e.key === 'Backspace')) {
        e.preventDefault();
        goUp();
      }
    });
    overlay.addEventListener('mousedown', (e) => {
      if (e.target === overlay) closeMarkdownQuickPicker();
    });
    overlay.querySelectorAll('[data-qp-mode]').forEach((b) =>
      b.addEventListener('click', () => setMode(b.getAttribute('data-qp-mode')))
    );

    entries = touchedEntries();
    render();
    ensureIndex();
    search();
    input.focus();
  }

  document.getElementById('mdv-md-open-btn')?.addEventListener('click', () => openMarkdownQuickPicker());

  window.addEventListener('popstate', (e) => {
    const f = e.state?.file || new URLSearchParams(location.search).get('file');
    const md = activeMdPane();
    if (f && md) loadDocumentInPane(md.id, f, { pushState: false, hash: location.hash });
  });

  // =========================================================================
  // CLICKUP OAUTH 2.0 + SIMPLE TASKS CONTROLLER
  // =========================================================================
  function escapeHtmlText(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  async function openExternalUrl(url) {
    if (!url) return;
    const normalized = normalizeTerminalUrl(url);
    if (normalized) {
      await openBrowserPicker(normalized);
      return;
    }
    try {
      await fetch('/api/open-external', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ url })
      });
    } catch {
      window.open(url, '_blank', 'noopener');
    }
  }

  function renderClickUpViewMode() {
    const showAuth = !cuState.connected || cuState.showingSettings;
    if (cuAuthViewEl) cuAuthViewEl.hidden = !showAuth;
    if (cuTasksViewEl) cuTasksViewEl.hidden = showAuth;
    if (cuBackTasksBtn) cuBackTasksBtn.hidden = !cuState.connected;
    if (cuDisconnectBtn) cuDisconnectBtn.hidden = !cuState.connected;

    if (cuTokenInput) {
      cuTokenInput.placeholder = cuState.hasSavedToken
        ? '•••••••• (token guardado — pega uno nuevo para reemplazar)'
        : 'pk_...';
    }
  }

  function formatRelativeUpdated(msStr) {
    const ms = Number(msStr);
    if (!ms || Number.isNaN(ms)) return '';
    const diffMin = Math.max(0, Math.floor((Date.now() - ms) / 60000));
    if (diffMin < 1) return 'ahora';
    if (diffMin < 60) return `hace ${diffMin}m`;
    const hrs = Math.floor(diffMin / 60);
    if (hrs < 24) return `hace ${hrs}h`;
    const days = Math.floor(hrs / 24);
    if (days < 30) return `hace ${days}d`;
    return new Date(ms).toLocaleDateString('es');
  }

  function cleanStatusCore(raw) {
    return String(raw || '')
      .trim()
      .toLowerCase()
      .replace(/^\d+[\.\)\-:\s]+/, '')
      .replace(/[_-]+/g, ' ')
      .replace(/\s+/g, ' ')
      .trim();
  }

  function isHiddenClickUpStatus(task) {
    if (task?.id && taskTerminals.has(task.id)) return false;
    const stType = String(task?.statusType || '').toLowerCase();
    if (stType === 'done' || stType === 'closed') return true;
    const core = cleanStatusCore(task?.status);
    if (
      core === 'done' ||
      core.startsWith('done ') ||
      core.endsWith(' done') ||
      core === 'closed' ||
      core === 'complete' ||
      core === 'completed'
    ) {
      return true;
    }
    if (core === 'to do' || core === 'todo' || core === 'next' || core.startsWith('next ')) {
      return true;
    }
    return false;
  }

  // Exact pipeline order: 5. staging -> 4. code review -> 3. in progress (-> any pinned terminal task)
  function getClickUpStatusRank(raw) {
    const core = cleanStatusCore(raw);
    if (core === 'staging' || core.includes('staging')) return 0;
    if (core === 'code review' || core.includes('review')) return 1;
    if (core === 'in progress' || core.includes('progress')) return 2;
    if (core === 'next' || core.startsWith('next ')) return 3;
    return 4;
  }

  function compareClickUpTasksByStatus(a, b) {
    const ra = getClickUpStatusRank(a.status);
    const rb = getClickUpStatusRank(b.status);
    if (ra !== rb) return ra - rb;
    const sa = cleanStatusCore(a.status);
    const sb = cleanStatusCore(b.status);
    if (sa !== sb) return sa.localeCompare(sb);
    return Number(b.dateUpdated || 0) - Number(a.dateUpdated || 0);
  }

  function sortClickUpTasksByStatus(list) {
    return [...list].sort(compareClickUpTasksByStatus);
  }

  function getClickUpTaskCreatorInfo(task) {
    const c = task?.creator;
    const rawName = String(c?.name || '').trim();
    if (!c || !rawName) {
      return {
        key: '__unknown__',
        id: null,
        name: 'Sin creador',
        initials: '?',
        color: '',
        isCurrentUser: false,
        isUnknown: true
      };
    }
    const idStr = c.id != null && c.id !== 0 ? String(c.id) : '';
    const key = idStr ? `id:${idStr}` : `name:${rawName.toLowerCase()}`;
    const isCurrentUser =
      cuState.currentUserId != null && idStr !== '' && idStr === String(cuState.currentUserId);
    const initials =
      String(c.initials || '').trim() ||
      rawName
        .split(/\s+/)
        .slice(0, 2)
        .map((p) => p[0] || '')
        .join('')
        .toUpperCase() ||
      '?';
    return {
      key,
      id: c.id ?? null,
      name: rawName,
      initials,
      color: sanitizeCssColor(c.color),
      isCurrentUser,
      isUnknown: false
    };
  }

  function compareClickUpTasksByCreator(a, b) {
    const ca = getClickUpTaskCreatorInfo(a);
    const cb = getClickUpTaskCreatorInfo(b);
    if (ca.key !== cb.key) {
      if (ca.isUnknown !== cb.isUnknown) return ca.isUnknown ? 1 : -1;
      if (ca.isCurrentUser !== cb.isCurrentUser) return ca.isCurrentUser ? -1 : 1;
      const nameCmp = ca.name.localeCompare(cb.name, 'es', { sensitivity: 'base' });
      if (nameCmp !== 0) return nameCmp;
      return ca.key.localeCompare(cb.key);
    }
    return compareClickUpTasksByStatus(a, b);
  }

  function sortClickUpTasksByCreator(list) {
    return [...list].sort(compareClickUpTasksByCreator);
  }

  function getClickUpTaskAssigneeInfo(task) {
    const list = Array.isArray(task?.assignees) ? task.assignees : [];
    const af = cuState.assigneeFilter || 'all';
    const primary =
      (af !== 'all' && af !== 'unassigned'
        ? list.find((item) => String(item?.id) === af)
        : null) || list[0];
    const rawName = String(primary?.name || '').trim();
    if (!primary || !rawName) {
      return {
        key: '__unassigned__',
        id: null,
        name: 'Sin asignar',
        initials: '—',
        color: '',
        isCurrentUser: false,
        isUnknown: true
      };
    }
    const idStr = primary.id != null && primary.id !== 0 ? String(primary.id) : '';
    const key = idStr ? `id:${idStr}` : `name:${rawName.toLowerCase()}`;
    const isCurrentUser =
      cuState.currentUserId != null && idStr !== '' && idStr === String(cuState.currentUserId);
    const initials =
      String(primary.initials || '').trim() ||
      rawName
        .split(/\s+/)
        .slice(0, 2)
        .map((p) => p[0] || '')
        .join('')
        .toUpperCase() ||
      '?';
    return {
      key,
      id: primary.id ?? null,
      name: rawName,
      initials,
      color: sanitizeCssColor(primary.color),
      isCurrentUser,
      isUnknown: false
    };
  }

  function compareClickUpTasksByAssignee(a, b) {
    const aa = getClickUpTaskAssigneeInfo(a);
    const ab = getClickUpTaskAssigneeInfo(b);
    if (aa.key !== ab.key) {
      if (aa.isUnknown !== ab.isUnknown) return aa.isUnknown ? 1 : -1;
      if (aa.isCurrentUser !== ab.isCurrentUser) return aa.isCurrentUser ? -1 : 1;
      const nameCmp = aa.name.localeCompare(ab.name, 'es', { sensitivity: 'base' });
      if (nameCmp !== 0) return nameCmp;
      return aa.key.localeCompare(ab.key);
    }
    return compareClickUpTasksByStatus(a, b);
  }

  function sortClickUpTasksForView(list) {
    const mode = cuState.groupBy;
    return [...list].sort((a, b) => {
      const termA = taskHasOpenTerminal(a);
      const termB = taskHasOpenTerminal(b);
      if (termA !== termB) return termA ? -1 : 1;
      if (mode === 'assignee') return compareClickUpTasksByAssignee(a, b);
      if (mode === 'creator') return compareClickUpTasksByCreator(a, b);
      return compareClickUpTasksByStatus(a, b);
    });
  }

  function getMergedAllKnownTasks() {
    const byId = new Map();
    for (const t of cuState.tasks) {
      if (t?.id) byId.set(t.id, t);
    }
    for (const [id, t] of cuState.pinnedTasks.entries()) {
      if (!byId.has(id)) byId.set(id, t);
    }
    return Array.from(byId.values());
  }

  function findClickUpTaskById(taskId) {
    if (!taskId) return null;
    return cuState.tasks.find((t) => t.id === taskId) || cuState.pinnedTasks.get(taskId) || null;
  }

  function taskHasOpenTerminal(task) {
    if (!task?.id) return false;
    const pid = taskTerminals.get(task.id);
    return Boolean(pid && termPanes.has(pid));
  }

  function getActivePipelineTasks() {
    return getMergedAllKnownTasks().filter((t) => !isHiddenClickUpStatus(t));
  }

  function getAreaBasePipelineTasks() {
    return getActivePipelineTasks();
  }

  function taskMatchesAreaFilter(task, areaFilter = cuState.areaFilter) {
    if (!areaFilter || areaFilter === 'all') return true;
    const areas = Array.isArray(task?.areas) ? task.areas : [];
    if (areaFilter === 'unclassified') return areas.length === 0;
    return areas.includes(areaFilter);
  }

  function syncClickUpAreaSelectOptions() {
    if (!cuAreaSelect) return;
    const baseTasks = getAreaBasePipelineTasks();
    const fixedOrder = [
      'Producto (Sietea y Sieteav2)',
      'Producto (Dashboard y móvil)',
      'Producto Interno',
      'Infraestructura y seguridad',
      'Automatizaciones Operativas'
    ];
    const discoveredExtras = new Set();
    let unclassifiedCount = 0;
    for (const t of baseTasks) {
      const areas = Array.isArray(t.areas) ? t.areas : [];
      if (areas.length === 0) {
        unclassifiedCount++;
      } else {
        for (const a of areas) {
          if (a && !fixedOrder.includes(a)) discoveredExtras.add(a);
        }
      }
    }

    const opts = [{ value: 'all', label: 'Todas las áreas' }];
    for (const a of fixedOrder) {
      opts.push({ value: a, label: CU_AREA_META[a]?.shortLabel || a });
    }
    for (const extra of Array.from(discoveredExtras).sort()) {
      opts.push({ value: extra, label: extra });
    }
    if (unclassifiedCount > 0) {
      opts.push({ value: 'unclassified', label: 'Sin área' });
    }

    if (!opts.some((o) => o.value === cuState.areaFilter)) {
      cuState.areaFilter = 'all';
      localStorage.setItem('mdv-cu-area', 'all');
    }

    cuAreaSelect.innerHTML = opts
      .map(
        (o) =>
          `<option value="${escapeHtmlText(o.value)}"${o.value === cuState.areaFilter ? ' selected' : ''}>${escapeHtmlText(o.label)}</option>`
      )
      .join('');
    cuAreaCombobox?.syncFromSelect();
  }

  function getScopedPipelineTasks() {
    return getAreaBasePipelineTasks().filter(
      (t) => taskHasOpenTerminal(t) || taskMatchesAreaFilter(t)
    );
  }

  function buildAssigneeSubTabs() {
    const activeTasks = getScopedPipelineTasks();
    const map = new Map(); // String(id) -> { id, name, initials, count }
    let unassignedCount = 0;

    for (const t of activeTasks) {
      const assignees = Array.isArray(t.assignees) ? t.assignees : [];
      if (assignees.length === 0) {
        unassignedCount++;
        continue;
      }
      for (const a of assignees) {
        const key = String(a.id);
        const existing = map.get(key);
        if (existing) {
          existing.count++;
        } else {
          map.set(key, {
            id: key,
            name: a.name || 'Usuario',
            initials: a.initials || '?',
            count: 1
          });
        }
      }
    }

    const entries = Array.from(map.values());
    const myKey = cuState.currentUserId != null ? String(cuState.currentUserId) : null;
    entries.sort((a, b) => {
      if (myKey) {
        if (a.id === myKey && b.id !== myKey) return -1;
        if (b.id === myKey && a.id !== myKey) return 1;
      }
      return a.name.localeCompare(b.name, 'es', { sensitivity: 'base' });
    });

    // Build concise short display names (first name, + last initial if collision)
    const firstNamesCount = new Map();
    for (const e of entries) {
      const fn = e.name.split(/\s+/)[0].toLowerCase();
      firstNamesCount.set(fn, (firstNamesCount.get(fn) || 0) + 1);
    }
    for (const e of entries) {
      const parts = e.name.split(/\s+/).filter(Boolean);
      const fn = parts[0] || e.name;
      if ((firstNamesCount.get(fn.toLowerCase()) || 0) > 1 && parts.length > 1) {
        e.shortName = `${fn} ${parts[1][0].toUpperCase()}.`;
      } else {
        e.shortName = fn;
      }
    }

    const tabs = [{ id: 'all', label: 'Todas', title: 'Todas las tareas activas', count: activeTasks.length }];
    for (const e of entries) {
      tabs.push({ id: e.id, label: e.shortName, title: e.name, count: e.count });
    }
    if (unassignedCount > 0) {
      tabs.push({ id: 'unassigned', label: 'Sin asignar', title: 'Tareas sin responsable', count: unassignedCount });
    }
    return tabs;
  }

  function renderClickUpAssigneeTabs() {
    if (!cuAssigneeTabsEl) return;
    const scopedTasks = getScopedPipelineTasks();
    const tabs = buildAssigneeSubTabs();
    if (!tabs.some((t) => t.id === cuState.assigneeFilter)) {
      cuState.assigneeFilter = 'all';
      localStorage.setItem('mdv-cu-assignee', 'all');
    }
    if (cuAssigneeScrollEl) {
      cuAssigneeScrollEl.hidden = scopedTasks.length === 0;
    }
    cuAssigneeTabsEl.innerHTML = tabs
      .map((tab) => {
        const isAct = tab.id === cuState.assigneeFilter;
        return `
          <button type="button" class="mdv-cu-subtab${isAct ? ' is-active' : ''}" role="tab" aria-selected="${isAct ? 'true' : 'false'}" data-cu-assignee="${escapeHtmlText(tab.id)}" title="${escapeHtmlText(tab.title)}">
            <span>${escapeHtmlText(tab.label)}</span>
            <span class="mdv-cu-subtab-count">${tab.count}</span>
          </button>`;
      })
      .join('');
    cuAssigneeOs?.update?.(true);
  }

  function cycleClickUpAssigneeTab(delta) {
    const tabs = buildAssigneeSubTabs();
    if (tabs.length <= 1) return;
    const curIdx = Math.max(0, tabs.findIndex((t) => t.id === cuState.assigneeFilter));
    const nextTab = tabs[(curIdx + delta + tabs.length) % tabs.length];
    cuState.assigneeFilter = nextTab.id;
    localStorage.setItem('mdv-cu-assignee', nextTab.id);
    cuState.selectedIdx = -1;
    renderClickUpAssigneeTabs();
    renderClickUpTasksList();
    cuAssigneeTabsEl?.querySelector('.mdv-cu-subtab.is-active')?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }

  function extractClientTaskIdToken(raw) {
    let s = String(raw || '').trim();
    if (!s) return '';
    const urlIdx = s.indexOf('clickup.com/t/');
    if (urlIdx !== -1) {
      s = s.slice(urlIdx + 'clickup.com/t/'.length).split(/[?#]/)[0].replace(/^\/+|\/+$/g, '');
      const parts = s.split('/');
      s = parts[parts.length - 1] || '';
    }
    s = s.replace(/^#+/, '').trim();
    if (s.length < 3 || s.length > 64 || !/^[A-Za-z0-9_-]+$/.test(s)) return '';
    return s;
  }

  function looksLikeTaskIdOrUrl(raw) {
    const trimmed = String(raw || '').trim();
    if (!trimmed) return false;
    if (trimmed.includes('clickup.com/t/') || trimmed.startsWith('#')) return Boolean(extractClientTaskIdToken(trimmed));
    const tok = extractClientTaskIdToken(trimmed);
    if (!tok) return false;
    if (/^[A-Za-z0-9_]+-\d+$/.test(tok)) return true; // Custom ID like FIN-123
    return tok.length >= 6 && /\d/.test(tok); // ClickUp ID like 86a4xyz12
  }

  function getFilteredClickUpTasks() {
    const af = cuState.assigneeFilter || 'all';
    const rawQ = (cuSearchInput?.value || '').trim();
    const q = rawQ.toLowerCase();
    const idToken = extractClientTaskIdToken(rawQ).toLowerCase();

    if (!q) {
      const subset = getScopedPipelineTasks().filter((t) => {
        if (taskHasOpenTerminal(t)) return true;
        const assignees = Array.isArray(t.assignees) ? t.assignees : [];
        if (af === 'unassigned') return assignees.length === 0;
        if (af !== 'all') return assignees.some((a) => String(a.id) === af);
        return true;
      });
      return sortClickUpTasksForView(subset);
    }

    // When searching, search across ALL known + looked-up tasks, and bypass assignee tab filter on exact ID/URL match
    const subset = getMergedAllKnownTasks().filter((t) => {
      const assignees = Array.isArray(t.assignees) ? t.assignees : [];
      const exactIdMatch =
        Boolean(idToken) &&
        (String(t.id || '').toLowerCase() === idToken || String(t.customId || '').toLowerCase() === idToken);

      if (exactIdMatch) return true;

      if (!taskHasOpenTerminal(t) && !taskMatchesAreaFilter(t)) return false;

      // For normal text search, keep hiding done/todo/next unless pinned, and respect active assignee tab
      if (isHiddenClickUpStatus(t) && !cuState.pinnedTasks.has(t.id)) return false;
      if (!taskHasOpenTerminal(t)) {
        if (af === 'unassigned' && assignees.length > 0) return false;
        if (af !== 'all' && af !== 'unassigned' && !assignees.some((a) => String(a.id) === af)) return false;
      }

      const hay = [
        t.customId || '',
        t.id || '',
        t.name || '',
        t.status || '',
        t.listName || '',
        t.folderName || '',
        t.creator?.name || '',
        ...assignees.map((a) => a.name || ''),
        ...(Array.isArray(t.tags) ? t.tags.map((tg) => tg?.name || '') : [])
      ]
        .join(' ')
        .toLowerCase();
      return hay.includes(q);
    });

    return sortClickUpTasksForView(subset);
  }

  function getTaskTermVisualSpec(termPane) {
    if (!termPane) {
      return {
        cardCls: '',
        badgeCls: 'is-none',
        hasDot: false,
        label: '>_ Terminal',
        title: 'Haz clic en la tarea para abrir un terminal'
      };
    }
    const isVisible = !termPane.isHidden;
    const cs = termPane.claudeState || 'none';
    const baseWord = isVisible ? 'Abierta' : 'Oculta';
    if (cs === 'working') {
      return {
        cardCls: 'has-term-claude-working',
        badgeCls: `${isVisible ? 'is-open' : 'is-hidden'} is-claude-working`,
        hasDot: true,
        label: `✦ ${baseWord}`,
        title: `Claude trabajando (${baseWord.toLowerCase()}) — clic en la tarea para ${isVisible ? 'ocultar en 2° plano' : 'mostrar'}`
      };
    }
    if (cs === 'waiting') {
      return {
        cardCls: 'has-term-claude-waiting',
        badgeCls: `${isVisible ? 'is-open' : 'is-hidden'} is-claude-waiting`,
        hasDot: true,
        label: `✦ ${baseWord}`,
        title: `Claude esperando tu respuesta (${baseWord.toLowerCase()}) — clic en la tarea para ${isVisible ? 'ocultar en 2° plano' : 'mostrar'}`
      };
    }
    if (isVisible) {
      return {
        cardCls: 'has-term-open',
        badgeCls: 'is-open',
        hasDot: true,
        label: '>_ Abierta',
        title: 'Terminal visible — clic en la tarea para ocultar en 2° plano'
      };
    }
    return {
      cardCls: 'has-term-hidden',
      badgeCls: 'is-hidden',
      hasDot: true,
      label: '>_ Oculta',
      title: 'Terminal activa en 2° plano — clic en la tarea para mostrar'
    };
  }

  function applyTermVisualSpecToCardEl(cardEl, itemKey, killAttrName) {
    if (!cardEl || !itemKey) return false;
    const paneId = taskTerminals.get(itemKey);
    const termPane = paneId ? termPanes.get(paneId) : null;
    const spec = getTaskTermVisualSpec(termPane);

    cardEl.classList.remove(
      'has-term-open',
      'has-term-hidden',
      'has-term-claude-working',
      'has-term-claude-waiting'
    );
    if (spec.cardCls) cardEl.classList.add(spec.cardCls);

    const badgeEl = cardEl.querySelector('.mdv-cu-term-badge');
    if (badgeEl) {
      badgeEl.className = `mdv-cu-term-badge ${spec.badgeCls}`;
      badgeEl.title = spec.title;
      badgeEl.innerHTML = spec.hasDot
        ? `<span class="mdv-cu-term-dot"></span><span>${escapeHtmlText(spec.label)}</span>`
        : escapeHtmlText(spec.label);
    }

    const wrapEl = cardEl.querySelector('.mdv-cu-term-wrap');
    if (wrapEl) {
      let killBtn = wrapEl.querySelector(`[${killAttrName}]`);
      if (termPane) {
        if (!killBtn) {
          killBtn = document.createElement('button');
          killBtn.type = 'button';
          killBtn.className = 'mdv-cu-term-kill';
          killBtn.setAttribute(killAttrName, itemKey);
          killBtn.title = 'Cerrar y terminar proceso del terminal';
          killBtn.textContent = '✕';
          if (badgeEl && badgeEl.nextSibling) {
            wrapEl.insertBefore(killBtn, badgeEl.nextSibling);
          } else {
            wrapEl.appendChild(killBtn);
          }
        }
      } else if (killBtn) {
        killBtn.remove();
      }
    }
    return true;
  }

  function syncSingleTaskCardTermBadge(taskId) {
    if (!taskId) return false;
    if (isGoogleCalendarItemKey(taskId)) {
      const cardEl = gcalListEl?.querySelector(
        `.mdv-gcal-item[data-gcal-item-key="${CSS.escape(taskId)}"]`
      );
      return applyTermVisualSpecToCardEl(cardEl, taskId, 'data-gcal-kill-term');
    }
    if (isGmailItemKey(taskId)) {
      const cardEl = gmailListEl?.querySelector(
        `.mdv-gmail-item[data-gmail-item-key="${CSS.escape(taskId)}"]`
      );
      return applyTermVisualSpecToCardEl(cardEl, taskId, 'data-gmail-kill-term');
    }
    if (isGitHubItemKey(taskId)) {
      const cardEl = ghListEl?.querySelector(
        `.mdv-gh-item[data-gh-item-key="${CSS.escape(taskId)}"]`
      );
      return applyTermVisualSpecToCardEl(cardEl, taskId, 'data-gh-kill-term');
    }
    if (!cuTaskListEl) return false;
    const cardEl = cuTaskListEl.querySelector(`.mdv-cu-task-item[data-cu-task-id="${CSS.escape(taskId)}"]`);
    return applyTermVisualSpecToCardEl(cardEl, taskId, 'data-cu-kill-term');
  }

  function syncTaskCardAfterTermChange(taskId) {
    if (!taskId) return;
    const pid = taskTerminals.get(taskId);
    const nowHasTerm = Boolean(pid && termPanes.has(pid));

    if (isGoogleCalendarItemKey(taskId)) {
      const cardEl = gcalListEl?.querySelector(
        `.mdv-gcal-item[data-gcal-item-key="${CSS.escape(taskId)}"]`
      );
      const wasInOpenGroup = cardEl?.getAttribute('data-cu-has-term') === '1';
      if (!cardEl || nowHasTerm !== wasInOpenGroup) {
        renderGoogleCalendarList();
        return;
      }
      syncSingleTaskCardTermBadge(taskId);
      return;
    }

    if (isGmailItemKey(taskId)) {
      const cardEl = gmailListEl?.querySelector(
        `.mdv-gmail-item[data-gmail-item-key="${CSS.escape(taskId)}"]`
      );
      const wasInOpenGroup = cardEl?.getAttribute('data-cu-has-term') === '1';
      if (!cardEl || nowHasTerm !== wasInOpenGroup) {
        renderGmailMessagesList();
        return;
      }
      syncSingleTaskCardTermBadge(taskId);
      return;
    }

    if (isGitHubItemKey(taskId)) {
      const cardEl = ghListEl?.querySelector(
        `.mdv-gh-item[data-gh-item-key="${CSS.escape(taskId)}"]`
      );
      const wasInOpenGroup = cardEl?.getAttribute('data-cu-has-term') === '1';
      if (!cardEl || nowHasTerm !== wasInOpenGroup) {
        renderGitHubBranchesList();
        return;
      }
      syncSingleTaskCardTermBadge(taskId);
      return;
    }

    const cardEl = cuTaskListEl?.querySelector(
      `.mdv-cu-task-item[data-cu-task-id="${CSS.escape(taskId)}"]`
    );
    const wasInOpenGroup = cardEl?.getAttribute('data-cu-has-term') === '1';
    if (!cardEl || nowHasTerm !== wasInOpenGroup) {
      renderClickUpTasksList();
      return;
    }
    syncSingleTaskCardTermBadge(taskId);
  }

  let bgJumpTargetPaneId = null;

  function isPaneFocusedInForeground(pane) {
    return Boolean(
      pane && !isPaneEffectivelyHidden(pane) && focusZone === 'terminal' && focusedTermPaneId === pane.id
    );
  }

  function syncPaneActivityBadge(pane) {
    if (!pane) return;
    const pill = pane.activityPillEl;
    pane.section.setAttribute('data-claude-state', pane.claudeState || 'none');
    if (pane.bgDone && pane.claudeState === 'none') {
      pane.section.setAttribute('data-bg-done', '1');
    } else {
      pane.section.removeAttribute('data-bg-done');
    }
    if (!pill) return;

    pill.classList.remove('is-working', 'is-waiting', 'is-done');
    if (pane.claudeState === 'working') {
      pill.textContent = 'En ejecución';
      pill.title = 'Proceso activo en esta consola';
      pill.classList.add('is-working');
      pill.hidden = false;
    } else if (pane.claudeState === 'waiting') {
      pill.textContent = 'Esperando';
      pill.title = 'Esta consola espera confirmación o entrada tuya';
      pill.classList.add('is-waiting');
      pill.hidden = false;
    } else if (pane.bgDone) {
      pill.textContent = '✓ Listo';
      pill.title = 'El comando en segundo plano terminó — clic en la consola para limpiar';
      pill.classList.add('is-done');
      pill.hidden = false;
    } else {
      pill.textContent = '';
      pill.hidden = true;
    }
  }

  function syncBackgroundActivityUi() {
    if (!bgActivityBtnEl) return;
    const waiting = [];
    const working = [];
    const done = [];
    const hiddenAll = [];

    for (const p of termPanes.values()) {
      if (p.isHidden) hiddenAll.push(p);
      if (isPaneFocusedInForeground(p)) continue;
      if (p.claudeState === 'waiting') waiting.push(p);
      else if (p.claudeState === 'working') working.push(p);
      else if (p.bgDone) done.push(p);
    }

    bgActivityBtnEl.classList.remove('is-working', 'is-waiting', 'is-done');
    if (waiting.length > 0) {
      bgJumpTargetPaneId = waiting[0].id;
      const n = waiting.length;
      bgActivityBtnEl.classList.add('is-waiting');
      bgActivityBtnEl.innerHTML = `<span class="mdv-bg-activity-dot"></span><span>${n} esperando</span>`;
      bgActivityBtnEl.title = 'Consola en segundo plano esperando tu respuesta — clic para abrirla';
      bgActivityBtnEl.hidden = false;
    } else if (working.length > 0) {
      bgJumpTargetPaneId = working[0].id;
      const n = working.length;
      bgActivityBtnEl.classList.add('is-working');
      bgActivityBtnEl.innerHTML = `<span class="mdv-bg-activity-dot"></span><span>${n} en 2° plano</span>`;
      bgActivityBtnEl.title = `${n} consola${n === 1 ? '' : 's'} ejecutando procesos en segundo plano — clic para ir`;
      bgActivityBtnEl.hidden = false;
    } else if (done.length > 0) {
      bgJumpTargetPaneId = done[0].id;
      const n = done.length;
      bgActivityBtnEl.classList.add('is-done');
      bgActivityBtnEl.innerHTML = `<span>✓ ${n} lista${n === 1 ? '' : 's'}</span>`;
      bgActivityBtnEl.title = 'Proceso en segundo plano finalizado — clic para ver la consola';
      bgActivityBtnEl.hidden = false;
    } else if (hiddenAll.length > 0) {
      bgJumpTargetPaneId = hiddenAll[0].id;
      const n = hiddenAll.length;
      bgActivityBtnEl.innerHTML = `<span>2° plano (${n})</span>`;
      bgActivityBtnEl.title = `${n} terminal${n === 1 ? '' : 'es'} oculta${n === 1 ? '' : 's'} en 2° plano — clic para mostrar`;
      bgActivityBtnEl.hidden = false;
    } else {
      bgJumpTargetPaneId = null;
      bgActivityBtnEl.hidden = true;
    }
    renderWorkspaceTabBar();
  }

  bgActivityBtnEl?.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    const pane = bgJumpTargetPaneId ? termPanes.get(bgJumpTargetPaneId) : null;
    if (!pane) return;
    if (pane.tabId && pane.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(pane.tabId, { focus: false, announce: false });
    }
    if (pane.isHidden) {
      showTerminalPane(pane.id);
    } else {
      setFocusZone('terminal', pane.id, false);
    }
  });

  function applyPaneClaudeStateImmediate(pane, next, rawClaudeActive = undefined) {
    const prev = pane.claudeState;
    const wasClaudeActive = Boolean(pane.claudeActive);
    const now = Date.now();
    const hasExplicitAgentFlag = typeof rawClaudeActive === 'boolean';
    const inStartupGrace = Boolean(
      pane.pendingAutoResumeClaude ||
        pane.hasQueuedClaudeStartup?.() ||
        (!pane._backendConfirmedClaudeActive && pane.claudeAutoResumeGraceUntil > now)
    );

    let nextClaudeActive = wasClaudeActive;
    if (pane.dedicatedInstabox) {
      nextClaudeActive = false;
    } else if (hasExplicitAgentFlag) {
      if (rawClaudeActive) {
        nextClaudeActive = true;
        pane._backendConfirmedClaudeActive = true;
        pane.claudeAutoResumeGraceUntil = 0;
      } else if (!inStartupGrace) {
        nextClaudeActive = false;
      }
    } else if (next !== 'none') {
      nextClaudeActive = true;
      pane._backendConfirmedClaudeActive = true;
      pane.claudeAutoResumeGraceUntil = 0;
    } else if (!inStartupGrace) {
      nextClaudeActive = false;
    }

    if (prev === next && wasClaudeActive === nextClaudeActive) return;

    if (next === 'working') {
      if (prev !== 'working') {
        pane.workingSince = now;
      }
      pane.lastWorkingAt = now;
      pane.bgDone = false;
    } else if (next === 'waiting') {
      pane.bgDone = false;
    } else if (prev === 'working') {
      const elapsed = pane.workingSince ? now - pane.workingSince : 0;
      pane.workingSince = 0;
      if (elapsed >= 2200 && !isPaneFocusedInForeground(pane)) {
        pane.bgDone = true;
      }
    }

    pane.claudeState = next;
    pane.claudeActive = nextClaudeActive;

    if (!nextClaudeActive && !inStartupGrace) {
      const hadClaude = wasClaudeActive || Boolean(pane.resumedClaudeSessionId);
      pane._backendConfirmedClaudeActive = false;
      pane.claudeWatchSince = 0;
      pane.claudeLaunchMode = '';
      pane.resumedClaudeSessionId = '';
      clearPaneClaudeSessionWatch(pane);
      if (hadClaude) {
        scheduleSaveWorkspaceState();
      }
    } else if (nextClaudeActive) {
      if (!pane.claudeWatchSince) {
        pane.claudeWatchSince = now;
      }
      if (!wasClaudeActive) {
        scheduleSaveWorkspaceState();
      }
      if ((!wasClaudeActive || prev === 'none') && !pane.taskMeta && !pane.worktreeMeta) {
        schedulePaneClaudeSessionProbe(pane, [480, 2100]);
      }
      if (!pane.resumedClaudeSessionId) {
        if (!wasClaudeActive || prev === 'none') {
          schedulePaneClaudeSessionIdTrack(pane, [800, 2600, 6000]);
        } else if (prev === 'working' && next === 'waiting') {
          schedulePaneClaudeSessionIdTrack(pane, [250, 1500]);
        }
      }
    }
    syncPaneActivityBadge(pane);
    syncBackgroundActivityUi();
    if (pane.taskMeta?.id) {
      if (!pane.isHidden && !pane.worktreeMeta && next !== 'none') {
        reconcilePrimaryTaskTerminal(pane.taskMeta.id, { preferredPaneId: pane.id });
      }
      syncSingleTaskCardTermBadge(pane.taskMeta.id);
      refreshTaskTerminalWorktrees();
    }
  }

  function setPaneClaudeState(pane, rawState, rawClaudeActive = undefined) {
    if (!pane) return;
    const next = rawState === 'working' || rawState === 'waiting' ? rawState : 'none';
    if (pane.stateStabilizeTimer) {
      clearTimeout(pane.stateStabilizeTimer);
      pane.stateStabilizeTimer = 0;
    }
    if (next === 'working') {
      pane.lastWorkingAt = Date.now();
      applyPaneClaudeStateImmediate(pane, 'working', rawClaudeActive);
      return;
    }
    if (next === 'none') {
      applyPaneClaudeStateImmediate(pane, 'none', rawClaudeActive);
      return;
    }
    // Transition to 'waiting': if the pane was very recently 'working', debounce briefly (700ms)
    // so rapid subagent / secondary-task handoffs never flash 'Esperando' <-> 'En ejecución' in the UI!
    if (pane.claudeState === 'working') {
      if (rawClaudeActive === true && !pane.claudeActive) {
        pane.claudeActive = true;
        scheduleSaveWorkspaceState();
      }
      const sinceWorking = Date.now() - (pane.lastWorkingAt || 0);
      if (sinceWorking < 950) {
        pane.stateStabilizeTimer = setTimeout(() => {
          pane.stateStabilizeTimer = 0;
          applyPaneClaudeStateImmediate(pane, 'waiting', rawClaudeActive);
        }, 700);
        return;
      }
    }
    applyPaneClaudeStateImmediate(pane, 'waiting', rawClaudeActive);
  }

  function renderTaskPrsHtml(taskId) {
    const prs = cuState.prsByTask.get(taskId);
    if (!prs || !prs.length) return '';
    return prs
      .map((pr) => {
        const sKey = escapeHtmlText(pr.statusKey || 'open');
        const sLabel = escapeHtmlText(pr.statusLabel || 'PR');
        const filesNum = Number(pr.changedFiles || 0);
        const filesTxt = `${filesNum} ${filesNum === 1 ? 'archivo' : 'archivos'}`;
        const addNum = Number(pr.additions || 0);
        const delNum = Number(pr.deletions || 0);
        let ciHtml = '';
        if (pr.ciState === 'SUCCESS') {
          ciHtml = `<span class="mdv-cu-pr-ci is-ok" title="Checks en verde (SUCCESS)">✓</span>`;
        } else if (pr.ciState === 'FAILURE' || pr.ciState === 'ERROR') {
          ciHtml = `<span class="mdv-cu-pr-ci is-fail" title="Checks fallando (${escapeHtmlText(pr.ciState)})">✕</span>`;
        } else if (pr.ciState === 'PENDING' || pr.ciState === 'EXPECTED') {
          ciHtml = `<span class="mdv-cu-pr-ci is-pending" title="Checks en ejecución">●</span>`;
        }
        const tip = `${pr.repo} #${pr.number} — ${pr.title || sLabel}`;
        return `
          <div class="mdv-cu-pr-row">
            <button type="button" class="mdv-cu-pr-pill is-pr-${sKey}" data-cu-open-url="${escapeHtmlText(pr.url)}" title="${escapeHtmlText(tip)}">
              <svg viewBox="0 0 16 16" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="M1.5 3.25a2.25 2.25 0 1 1 3 2.122v5.256a2.251 2.251 0 1 1-1.5 0V5.372A2.25 2.25 0 0 1 1.5 3.25Zm5.677-.177L9.573.677A.25.25 0 0 1 10 .854V2.5h1A2.5 2.5 0 0 1 13.5 5v5.628a2.251 2.251 0 1 1-1.5 0V5a1 1 0 0 0-1-1h-1v1.646a.25.25 0 0 1-.427.177L7.177 3.427a.25.25 0 0 1 0-.354ZM3.75 2.5a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Zm0 9.5a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Zm8.25.75a.75.75 0 1 0 1.5 0 .75.75 0 0 0-1.5 0Z"/></svg>
              <span class="mdv-cu-pr-repo">${escapeHtmlText(pr.repo)} #${pr.number}</span>
              <span class="mdv-cu-pr-sep">·</span>
              <span class="mdv-cu-pr-state">${sLabel}</span>
              ${ciHtml}
            </button>
            <span class="mdv-cu-pr-stats" title="${filesNum} archivos modificados (+${addNum} / -${delNum} líneas)">
              <span class="mdv-cu-pr-files">${filesTxt}</span>
              <span class="mdv-cu-pr-add">+${addNum}</span>
              <span class="mdv-cu-pr-del">−${delNum}</span>
            </span>
          </div>`;
      })
      .join('');
  }

  function syncTaskCardsPrSlots(taskIds) {
    if (!cuTaskListEl) return;
    for (const tid of taskIds) {
      const slot = cuTaskListEl.querySelector(
        `.mdv-cu-task-item[data-cu-task-id="${CSS.escape(tid)}"] [data-cu-pr-slot]`
      );
      if (!slot) continue;
      const html = renderTaskPrsHtml(tid);
      slot.innerHTML = html;
      slot.hidden = !html;
    }
  }

  async function fetchGitHubPrsForTasks(tasksList, { refresh = false } = {}) {
    if (!Array.isArray(tasksList) || !tasksList.length) return;
    const payloadTasks = tasksList
      .filter((t) => t?.id)
      .map((t) => ({
        id: t.id,
        code: resolveTaskCloseCode(t)
      }));
    if (!payloadTasks.length) return;

    try {
      const res = await fetch('/api/github/task-prs', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ tasks: payloadTasks, refresh })
      });
      if (!res.ok) return;
      const data = await res.json();
      if (!data?.available || !data?.prsByTask) return;
      const updatedIds = [];
      for (const [tid, prs] of Object.entries(data.prsByTask)) {
        cuState.prsByTask.set(tid, Array.isArray(prs) ? prs : []);
        updatedIds.push(tid);
      }
      if (updatedIds.length) {
        syncTaskCardsPrSlots(updatedIds);
      }
    } catch {}
  }

  // =========================================================================
  // CLAUDE CONVERSATIONS PER CLICKUP TASK (DROPDOWN + `claude --resume`)
  // =========================================================================
  let cuSessionsPopoverEl = null;
  const cuSessionsMenuState = {
    open: false,
    taskId: '',
    anchorEl: null,
    loading: false
  };

  function isCuSessionsMenuOpen() {
    return Boolean(cuSessionsMenuState.open && cuSessionsPopoverEl && !cuSessionsPopoverEl.hidden);
  }

  function renderTaskClaudeSessionsBtnHtml(taskId) {
    const list = cuState.claudeSessionsByTask.get(taskId) || [];
    const count = list.length;
    const cls = count > 0 ? 'mdv-cu-sessions-btn has-sessions' : 'mdv-cu-sessions-btn';
    const tip =
      count > 0
        ? `${count} ${count === 1 ? 'conversación' : 'conversaciones'} de Claude sobre esta tarea — clic para elegir y abrir con claude --resume`
        : 'Conversaciones de Claude sobre esta tarea (claude --resume)';
    return `<button type="button" class="${cls}" data-cu-sessions-btn="${escapeHtmlText(taskId)}" aria-haspopup="true" title="${escapeHtmlAttr(tip)}"><span class="mdv-cu-sessions-icon">💬</span><span class="mdv-cu-sessions-count" data-cu-sessions-count${count > 0 ? '' : ' hidden'}>${count > 0 ? count : ''}</span><span class="mdv-cu-sessions-caret">▾</span></button>`;
  }

  function syncTaskCardsSessionsButtons(taskIds) {
    if (!cuTaskListEl) return;
    for (const tid of taskIds) {
      const btn = cuTaskListEl.querySelector(
        `.mdv-cu-task-item[data-cu-task-id="${CSS.escape(tid)}"] [data-cu-sessions-btn]`
      );
      if (!btn) continue;
      const list = cuState.claudeSessionsByTask.get(tid) || [];
      const count = list.length;
      btn.classList.toggle('has-sessions', count > 0);
      btn.title =
        count > 0
          ? `${count} ${count === 1 ? 'conversación' : 'conversaciones'} de Claude sobre esta tarea — clic para elegir y abrir con claude --resume`
          : 'Conversaciones de Claude sobre esta tarea (claude --resume)';
      const countEl = btn.querySelector('[data-cu-sessions-count]');
      if (countEl) {
        countEl.textContent = count > 0 ? String(count) : '';
        countEl.hidden = count === 0;
      }
    }
  }

  const NOISE_TASK_CODE_PREFIXES = new Set([
    'UTF', 'SHA', 'AES', 'RSA', 'ISO', 'RFC', 'HTTP', 'HTTPS', 'IPV', 'TLS', 'SSL',
    'SSH', 'WSL', 'WIN', 'MACOS', 'UBUNTU', 'DEBIAN', 'LINUX', 'NODE', 'RUST',
    'GPT', 'CLAUDE', 'SONNET', 'OPUS', 'HAIKU', 'ARM', 'X86', 'AMD', 'BASE',
    'CSS', 'HTML', 'JSON', 'PORT', 'LINE', 'STEP', 'FASE', 'PHASE'
  ]);

  function resolveStrictTaskCodeForSessions(task) {
    if (task?.customId) {
      const cleanCustom = String(task.customId).trim().replace(/^#/, '');
      if (cleanCustom.length >= 3) return cleanCustom;
    }
    // Only fall back to task title when it contains an explicit ALL-CAPS ticket key (`DEV-404`),
    // avoiding false matches on lowercase/technical words like `utf-8`, `node-20` or `Fase-2`!
    const m = String(task?.name || '').match(/\b([A-Z]{2,10})-(\d{1,8})\b/);
    if (m && !NOISE_TASK_CODE_PREFIXES.has(m[1])) {
      return `${m[1]}-${m[2]}`;
    }
    return undefined;
  }

  async function fetchTaskClaudeSessions(tasksList) {
    if (!Array.isArray(tasksList) || !tasksList.length) return;
    const payloadTasks = tasksList
      .filter((t) => t?.id)
      .map((t) => ({
        id: t.id,
        code: resolveStrictTaskCodeForSessions(t)
      }));
    if (!payloadTasks.length) return;

    const wslHint = resolveTaskTerminalSpawnSpec().wslDistro || undefined;
    try {
      const res = await fetch('/api/clickup/task-claude-sessions', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ tasks: payloadTasks, wslDistro: wslHint })
      });
      if (!res.ok) return;
      const data = await res.json();
      if (!data?.ok || !data?.sessionsByTask) return;
      const updatedIds = [];
      for (const pt of payloadTasks) {
        const incoming = data.sessionsByTask[pt.id];
        const arr = Array.isArray(incoming) ? incoming : [];
        cuState.claudeSessionsByTask.set(pt.id, arr);
        updatedIds.push(pt.id);
      }
      if (updatedIds.length) {
        syncTaskCardsSessionsButtons(updatedIds);
      }
      if (isCuSessionsMenuOpen() && updatedIds.includes(cuSessionsMenuState.taskId)) {
        renderCuSessionsPopoverContent();
        positionCuSessionsPopover();
      }
    } catch {}
  }

  function ensureCuSessionsPopoverDom() {
    if (cuSessionsPopoverEl) return cuSessionsPopoverEl;
    const pop = document.createElement('div');
    pop.id = 'mdv-cu-sessions-popover';
    pop.className = 'mdv-cu-sessions-popover';
    pop.hidden = true;
    document.body.appendChild(pop);

    pop.addEventListener('pointerover', (ev) => {
      const itemBtn = ev.target.closest?.('[data-cu-resume-idx]');
      if (!itemBtn) return;
      const idx = Number(itemBtn.getAttribute('data-cu-resume-idx'));
      const taskId = cuSessionsMenuState.taskId;
      const sessions = cuState.claudeSessionsByTask.get(taskId) || [];
      const chosen = Number.isInteger(idx) ? sessions[idx] : null;
      if (chosen) {
        const fallbackSpec = resolveTaskTerminalSpawnSpec();
        requestPtyPrewarm({
          cwd: chosen.cwd || fallbackSpec.cwd,
          wslDistro: chosen.wslDistro || fallbackSpec.wslDistro
        });
      }
    });

    pop.addEventListener('click', async (ev) => {
      const refreshBtn = ev.target.closest('[data-cu-sessions-refresh]');
      if (refreshBtn) {
        ev.preventDefault();
        ev.stopPropagation();
        const task = findClickUpTaskById(cuSessionsMenuState.taskId);
        if (task) {
          cuSessionsMenuState.loading = true;
          renderCuSessionsPopoverContent();
          await fetchTaskClaudeSessions([task]);
          cuSessionsMenuState.loading = false;
          renderCuSessionsPopoverContent();
          positionCuSessionsPopover();
        }
        return;
      }

      const itemBtn = ev.target.closest('[data-cu-resume-idx]');
      if (itemBtn) {
        ev.preventDefault();
        ev.stopPropagation();
        const idx = Number(itemBtn.getAttribute('data-cu-resume-idx'));
        const taskId = cuSessionsMenuState.taskId;
        const sessions = cuState.claudeSessionsByTask.get(taskId) || [];
        const chosen = Number.isInteger(idx) ? sessions[idx] : null;
        const task = findClickUpTaskById(taskId);
        if (task && chosen) {
          resumeTaskClaudeSession(task, chosen);
        }
      }
    });

    document.addEventListener('mousedown', (ev) => {
      if (!isCuSessionsMenuOpen()) return;
      if (cuSessionsPopoverEl.contains(ev.target)) return;
      if (cuSessionsMenuState.anchorEl && cuSessionsMenuState.anchorEl.contains(ev.target)) return;
      closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });
    });

    window.addEventListener(
      'scroll',
      (ev) => {
        if (!isCuSessionsMenuOpen()) return;
        if (cuSessionsPopoverEl && cuSessionsPopoverEl.contains(ev.target)) return;
        closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });
      },
      true
    );

    window.addEventListener('resize', () => {
      if (isCuSessionsMenuOpen()) {
        closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });
      }
    });

    cuSessionsPopoverEl = pop;
    return pop;
  }

  function closeTaskClaudeSessionsMenu({ restoreTerminalFocus = false } = {}) {
    if (cuSessionsMenuState.anchorEl) {
      cuSessionsMenuState.anchorEl.classList.remove('is-open');
      cuSessionsMenuState.anchorEl.setAttribute('aria-expanded', 'false');
    }
    cuSessionsMenuState.open = false;
    cuSessionsMenuState.taskId = '';
    cuSessionsMenuState.anchorEl = null;
    cuSessionsMenuState.loading = false;
    if (cuSessionsPopoverEl) {
      cuSessionsPopoverEl.hidden = true;
    }
    if (restoreTerminalFocus && focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  }

  function positionCuSessionsPopover() {
    if (!cuSessionsPopoverEl || cuSessionsPopoverEl.hidden || !cuSessionsMenuState.anchorEl) return;
    const anchorRect = cuSessionsMenuState.anchorEl.getBoundingClientRect();
    const popRect = cuSessionsPopoverEl.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const margin = 8;

    let left = anchorRect.right - popRect.width;
    if (left < margin) left = margin;
    if (left + popRect.width > vw - margin) left = Math.max(margin, vw - popRect.width - margin);

    let top = anchorRect.bottom + 5;
    if (top + popRect.height > vh - margin && anchorRect.top - popRect.height - 5 >= margin) {
      top = anchorRect.top - popRect.height - 5;
    }

    cuSessionsPopoverEl.style.left = `${Math.round(left)}px`;
    cuSessionsPopoverEl.style.top = `${Math.round(top)}px`;
  }

  function renderCuSessionsPopoverContent() {
    const pop = ensureCuSessionsPopoverDom();
    const taskId = cuSessionsMenuState.taskId;
    const task = findClickUpTaskById(taskId);
    const code = task ? task.customId || `#${task.id}` : taskId;
    const sessions = cuState.claudeSessionsByTask.get(taskId) || [];

    let bodyHtml = '';
    if (cuSessionsMenuState.loading && sessions.length === 0) {
      bodyHtml = `<div class="mdv-cu-sessions-empty">Buscando conversaciones de Claude…</div>`;
    } else if (sessions.length === 0) {
      bodyHtml = `<div class="mdv-cu-sessions-empty">No se encontraron conversaciones de Claude asociadas a <strong>${escapeHtmlText(code)}</strong>.</div>`;
    } else {
      const fallbackSpec = resolveTaskTerminalSpawnSpec();
      for (const s of sessions.slice(0, 2)) {
        requestPtyPrewarm({
          cwd: s.cwd || fallbackSpec.cwd,
          wslDistro: s.wslDistro || fallbackSpec.wslDistro
        });
      }
      bodyHtml = `<div class="mdv-cu-sessions-list">${sessions
        .map((s, idx) => {
          const relTime = s.updatedAt ? formatRelativeUpdated(String(s.updatedAt)) : '';
          const msgCount = Number(s.messageCount || 0);
          const msgLabel = msgCount > 0 ? `${msgCount} ${msgCount === 1 ? 'msg' : 'msgs'}` : '';
          const shortId = String(s.sessionId || '').slice(0, 8);
          const branchHtml = s.gitBranch
            ? `<span class="mdv-cu-sess-pill is-branch">⎇ ${escapeHtmlText(s.gitBranch)}</span>`
            : '';
          const cwdHtml = s.displayCwd
            ? `<span class="mdv-cu-sess-cwd" title="${escapeHtmlAttr(s.displayCwd)}">${escapeHtmlText(s.displayCwd)}</span>`
            : '';
          const subPromptHtml = s.lastPrompt
            ? `<div class="mdv-cu-sess-sub">${escapeHtmlText(s.lastPrompt)}</div>`
            : '';
          return `
            <button type="button" class="mdv-cu-sess-item" data-cu-resume-idx="${idx}" title="Abrir terminal con: claude --resume ${escapeHtmlAttr(s.sessionId)}">
              <div class="mdv-cu-sess-title">${escapeHtmlText(s.title || 'Conversación de Claude')}</div>
              ${subPromptHtml}
              <div class="mdv-cu-sess-meta">
                ${branchHtml}
                ${cwdHtml}
                ${msgLabel ? `<span>${escapeHtmlText(msgLabel)}</span>` : ''}
                ${relTime ? `<span>${escapeHtmlText(relTime)}</span>` : ''}
                <span class="mdv-cu-sess-id">#${escapeHtmlText(shortId)}</span>
              </div>
            </button>`;
        })
        .join('')}</div>`;
    }

    pop.innerHTML = `
      <div class="mdv-pop-head">
        <span>Claude --resume · ${escapeHtmlText(code)}</span>
        <button type="button" class="mdv-pane-btn" data-cu-sessions-refresh title="Reescanear conversaciones de Claude">↻</button>
      </div>
      ${bodyHtml}
    `;
  }

  async function toggleTaskClaudeSessionsMenu(taskId, anchorBtn) {
    if (!taskId || !anchorBtn) return;
    if (isCuSessionsMenuOpen() && cuSessionsMenuState.taskId === taskId) {
      closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });
      return;
    }

    closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });
    closeClickUpTagPopover({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    closeHomeMenu({ restoreTerminalFocus: false });
    closeSettingsMenu({ restoreTerminalFocus: false });

    const pop = ensureCuSessionsPopoverDom();
    cuSessionsMenuState.open = true;
    cuSessionsMenuState.taskId = taskId;
    cuSessionsMenuState.anchorEl = anchorBtn;
    cuSessionsMenuState.loading = true;
    anchorBtn.classList.add('is-open');
    anchorBtn.setAttribute('aria-expanded', 'true');

    renderCuSessionsPopoverContent();
    pop.hidden = false;
    positionCuSessionsPopover();

    const task = findClickUpTaskById(taskId);
    if (task) {
      await fetchTaskClaudeSessions([task]);
    }
    if (cuSessionsMenuState.open && cuSessionsMenuState.taskId === taskId) {
      cuSessionsMenuState.loading = false;
      renderCuSessionsPopoverContent();
      positionCuSessionsPopover();
    }
  }

  // =========================================================================
  // CLICKUP TASK TAG CHIPS & SPACE TAG PICKER / CREATOR POPOVER
  // =========================================================================
  const CU_NEW_TAG_COLORS = ['#ef4444', '#f59e0b', '#10b981', '#3b82f6', '#8b5cf6', '#ec4899'];
  let cuTagPopoverEl = null;
  let cuTagPopInputEl = null;
  let cuTagPopListEl = null;
  let cuTagPopCreateBoxEl = null;
  const cuTagMenuState = {
    open: false,
    taskId: '',
    spaceId: '',
    anchorEl: null,
    loading: false,
    query: '',
    highlightIdx: 0,
    selectedColor: CU_NEW_TAG_COLORS[3],
    visibleItems: [] // [{ kind: 'tag', tag } | { kind: 'create', name }]
  };

  function isCuTagMenuOpen() {
    return Boolean(cuTagMenuState.open && cuTagPopoverEl && !cuTagPopoverEl.hidden);
  }

  function renderClickUpTaskTagsRowHtml(t) {
    if (!t?.id) return '';
    const tags = Array.isArray(t.tags) ? t.tags.filter((tg) => tg?.name) : [];
    const chipsHtml = tags
      .map((tg) => {
        const safeColor =
          sanitizeCssColor(tg.bgColor) || sanitizeCssColor(tg.fgColor) || '#64748b';
        return `<span class="mdv-cu-tag-chip" style="--cu-tag-color:${escapeHtmlAttr(safeColor)}" title="Etiqueta: ${escapeHtmlAttr(tg.name)}"><span class="mdv-cu-tag-dot" aria-hidden="true"></span><span class="mdv-cu-tag-label">${escapeHtmlText(tg.name)}</span><button type="button" class="mdv-cu-tag-remove" data-cu-remove-tag="${escapeHtmlAttr(tg.name)}" data-cu-tag-task="${escapeHtmlAttr(t.id)}" title="Quitar etiqueta ${escapeHtmlAttr(tg.name)}" aria-label="Quitar etiqueta ${escapeHtmlAttr(tg.name)}">×</button></span>`;
      })
      .join('');
    const isPopOpen = isCuTagMenuOpen() && cuTagMenuState.taskId === t.id;
    const addLabel = tags.length > 0 ? '+' : '+ Etiqueta';
    const addBtnHtml = `<button type="button" class="mdv-cu-tag-add-btn${isPopOpen ? ' is-open' : ''}" data-cu-add-tag="${escapeHtmlAttr(t.id)}" aria-haspopup="true" aria-expanded="${isPopOpen ? 'true' : 'false'}" title="Ver o agregar etiquetas">${addLabel}</button>`;
    return `<div class="mdv-cu-tags-row" data-cu-tags-slot="${escapeHtmlAttr(t.id)}">${chipsHtml}${addBtnHtml}</div>`;
  }

  function syncSingleTaskCardTagsDom(taskId) {
    if (!taskId || !cuTaskListEl) return;
    const task = findClickUpTaskById(taskId);
    if (!task) return;
    const slot = cuTaskListEl.querySelector(
      `.mdv-cu-task-item[data-cu-task-id="${CSS.escape(taskId)}"] [data-cu-tags-slot]`
    );
    if (!slot) return;
    const temp = document.createElement('div');
    temp.innerHTML = renderClickUpTaskTagsRowHtml(task);
    const nextRow = temp.firstElementChild;
    if (!nextRow) return;
    slot.replaceWith(nextRow);
    if (isCuTagMenuOpen() && cuTagMenuState.taskId === taskId) {
      const nextBtn = nextRow.querySelector('[data-cu-add-tag]');
      if (nextBtn) {
        cuTagMenuState.anchorEl = nextBtn;
      }
    }
  }

  function applyLocalClickUpTaskTagsPatch(taskId, computeNextTags) {
    if (!taskId) return null;
    let prevTags = null;
    let updatedTask = null;
    const patchObj = (t) => {
      if (!t || t.id !== taskId) return;
      if (!prevTags) {
        prevTags = Array.isArray(t.tags) ? t.tags.map((x) => ({ ...x })) : [];
      }
      t.tags = computeNextTags(Array.isArray(t.tags) ? t.tags : []);
      updatedTask = t;
    };
    for (const t of cuState.tasks) {
      if (t?.id === taskId) patchObj(t);
    }
    if (cuState.pinnedTasks.has(taskId)) {
      patchObj(cuState.pinnedTasks.get(taskId));
    }
    syncSingleTaskCardTagsDom(taskId);
    return { prevTags: prevTags || [], task: updatedTask };
  }

  function getMergedSpaceTagsForTask(task) {
    const map = new Map(); // lowerName -> { name, bgColor, fgColor }
    const addCandidate = (tg) => {
      const name = String(tg?.name || '').trim();
      if (!name) return;
      const key = name.toLowerCase();
      const prev = map.get(key);
      if (!prev) {
        map.set(key, {
          name,
          bgColor: tg.bgColor || null,
          fgColor: tg.fgColor || null
        });
      } else {
        if (!prev.bgColor && tg.bgColor) prev.bgColor = tg.bgColor;
        if (!prev.fgColor && tg.fgColor) prev.fgColor = tg.fgColor;
      }
    };

    const sid = String(task?.spaceId || '').trim();
    if (sid && cuState.spaceTagsBySpaceId.has(sid)) {
      for (const tg of cuState.spaceTagsBySpaceId.get(sid) || []) {
        addCandidate(tg);
      }
    }
    if (Array.isArray(task?.tags)) {
      for (const tg of task.tags) addCandidate(tg);
    }
    for (const other of getMergedAllKnownTasks()) {
      if (sid && other?.spaceId && String(other.spaceId) !== sid) continue;
      if (Array.isArray(other?.tags)) {
        for (const tg of other.tags) addCandidate(tg);
      }
    }
    return Array.from(map.values());
  }

  async function fetchSpaceTagsForClickUpSpace(spaceId, { refresh = false } = {}) {
    const sid = String(spaceId || '').trim();
    if (!sid) return [];
    if (!refresh && cuState.spaceTagsBySpaceId.has(sid)) {
      return cuState.spaceTagsBySpaceId.get(sid) || [];
    }
    try {
      const qs = new URLSearchParams({ spaceId: sid });
      if (refresh) qs.set('refresh', 'true');
      const res = await fetch(`/api/clickup/space-tags?${qs.toString()}`, { cache: 'no-store' });
      const data = await res.json().catch(() => ({}));
      if (res.ok && data?.ok && Array.isArray(data.tags)) {
        cuState.spaceTagsBySpaceId.set(sid, data.tags);
        return data.tags;
      }
    } catch {}
    return cuState.spaceTagsBySpaceId.get(sid) || [];
  }

  async function addTagToClickUpTask(task, tagSpec, { createInSpace = false } = {}) {
    if (!task?.id) return;
    const cleanName = String(tagSpec?.name || '').trim();
    if (!cleanName) return;
    const low = cleanName.toLowerCase();
    const curTags = Array.isArray(task.tags) ? task.tags : [];
    if (curTags.some((tg) => String(tg?.name || '').trim().toLowerCase() === low)) {
      return;
    }

    const bgColor = sanitizeCssColor(tagSpec?.bgColor) || '#3b82f6';
    const fgColor = sanitizeCssColor(tagSpec?.fgColor) || '#ffffff';
    const newEntry = { name: cleanName, bgColor, fgColor };

    const snap = applyLocalClickUpTaskTagsPatch(task.id, (prev) => [...prev, newEntry]);
    if (task.spaceId) {
      const sid = String(task.spaceId);
      const cached = cuState.spaceTagsBySpaceId.get(sid) || [];
      if (!cached.some((x) => String(x?.name || '').trim().toLowerCase() === low)) {
        cuState.spaceTagsBySpaceId.set(sid, [...cached, newEntry]);
      }
    }
    if (isCuTagMenuOpen() && cuTagMenuState.taskId === task.id) {
      if (createInSpace && cuTagPopInputEl) {
        cuTagPopInputEl.value = '';
        cuTagMenuState.query = '';
        cuTagMenuState.highlightIdx = 0;
      }
      renderClickUpTagPopoverList();
      positionClickUpTagPopover();
    }

    try {
      const res = await fetch('/api/clickup/task-tag', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          taskId: task.id,
          spaceId: task.spaceId || undefined,
          tagName: cleanName,
          bgColor,
          fgColor,
          createInSpace: Boolean(createInSpace)
        })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data?.ok) {
        throw new Error(data?.error || 'No se pudo agregar la etiqueta en ClickUp.');
      }
      showToast(`Etiqueta agregada: ${cleanName}`);
    } catch (err) {
      if (snap) {
        applyLocalClickUpTaskTagsPatch(task.id, () => snap.prevTags);
      }
      if (isCuTagMenuOpen() && cuTagMenuState.taskId === task.id) {
        renderClickUpTagPopoverList();
        positionClickUpTagPopover();
      }
      showToast(err?.message || 'Error al agregar etiqueta en ClickUp');
    }
  }

  async function removeTagFromClickUpTask(task, tagName) {
    if (!task?.id) return;
    const cleanName = String(tagName || '').trim();
    if (!cleanName) return;
    const low = cleanName.toLowerCase();

    const snap = applyLocalClickUpTaskTagsPatch(task.id, (prev) =>
      prev.filter((tg) => String(tg?.name || '').trim().toLowerCase() !== low)
    );
    if (isCuTagMenuOpen() && cuTagMenuState.taskId === task.id) {
      renderClickUpTagPopoverList();
      positionClickUpTagPopover();
    }

    try {
      const res = await fetch('/api/clickup/task-tag/remove', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          taskId: task.id,
          tagName: cleanName
        })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data?.ok) {
        throw new Error(data?.error || 'No se pudo quitar la etiqueta en ClickUp.');
      }
      showToast(`Etiqueta quitada: ${cleanName}`);
    } catch (err) {
      if (snap) {
        applyLocalClickUpTaskTagsPatch(task.id, () => snap.prevTags);
      }
      if (isCuTagMenuOpen() && cuTagMenuState.taskId === task.id) {
        renderClickUpTagPopoverList();
        positionClickUpTagPopover();
      }
      showToast(err?.message || 'Error al quitar etiqueta en ClickUp');
    }
  }

  function closeClickUpTagPopover({ restoreTerminalFocus = false } = {}) {
    if (cuTagMenuState.anchorEl) {
      cuTagMenuState.anchorEl.classList.remove('is-open');
      cuTagMenuState.anchorEl.setAttribute('aria-expanded', 'false');
    }
    cuTagMenuState.open = false;
    cuTagMenuState.taskId = '';
    cuTagMenuState.spaceId = '';
    cuTagMenuState.anchorEl = null;
    cuTagMenuState.loading = false;
    cuTagMenuState.query = '';
    cuTagMenuState.highlightIdx = 0;
    cuTagMenuState.visibleItems = [];
    if (cuTagPopoverEl) {
      cuTagPopoverEl.hidden = true;
    }
    if (restoreTerminalFocus && focusZone === 'terminal') {
      requestAnimationFrame(() => activeTermPane()?.term?.focus?.());
    }
  }

  function positionClickUpTagPopover() {
    if (!cuTagPopoverEl || cuTagPopoverEl.hidden || !cuTagMenuState.anchorEl) return;
    const anchorRect = cuTagMenuState.anchorEl.getBoundingClientRect();
    const popRect = cuTagPopoverEl.getBoundingClientRect();
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    const margin = 8;

    let left = anchorRect.left;
    if (left + popRect.width > vw - margin) {
      left = Math.max(margin, vw - popRect.width - margin);
    }
    if (left < margin) left = margin;

    let top = anchorRect.bottom + 5;
    if (top + popRect.height > vh - margin && anchorRect.top - popRect.height - 5 >= margin) {
      top = anchorRect.top - popRect.height - 5;
    }

    cuTagPopoverEl.style.left = `${Math.round(left)}px`;
    cuTagPopoverEl.style.top = `${Math.round(top)}px`;
  }

  function activateHighlightedClickUpTagItem() {
    const task = findClickUpTaskById(cuTagMenuState.taskId);
    if (!task) return;
    const items = cuTagMenuState.visibleItems;
    if (!items.length) return;
    const idx = Math.max(0, Math.min(items.length - 1, cuTagMenuState.highlightIdx));
    const item = items[idx];
    if (!item) return;

    if (item.kind === 'create') {
      addTagToClickUpTask(
        task,
        {
          name: item.name,
          bgColor: cuTagMenuState.selectedColor,
          fgColor: '#ffffff'
        },
        { createInSpace: true }
      );
      return;
    }
    if (item.kind === 'tag' && item.tag) {
      const low = String(item.tag.name || '').trim().toLowerCase();
      const assigned = (Array.isArray(task.tags) ? task.tags : []).some(
        (tg) => String(tg?.name || '').trim().toLowerCase() === low
      );
      if (assigned) {
        removeTagFromClickUpTask(task, item.tag.name);
      } else {
        addTagToClickUpTask(task, item.tag, { createInSpace: false });
      }
    }
  }

  function renderClickUpTagPopoverList() {
    if (!cuTagPopListEl || !cuTagPopCreateBoxEl) return;
    const task = findClickUpTaskById(cuTagMenuState.taskId);
    if (!task) return;

    const assignedSet = new Set(
      (Array.isArray(task.tags) ? task.tags : [])
        .map((tg) => String(tg?.name || '').trim().toLowerCase())
        .filter(Boolean)
    );
    const allTags = getMergedSpaceTagsForTask(task);
    const rawQ = String(cuTagMenuState.query || '').trim();
    const lowQ = rawQ.toLowerCase();

    const filtered = allTags
      .filter((tg) => !lowQ || tg.name.toLowerCase().includes(lowQ))
      .sort((a, b) => {
        const aOn = assignedSet.has(a.name.toLowerCase());
        const bOn = assignedSet.has(b.name.toLowerCase());
        if (aOn !== bOn) return aOn ? -1 : 1;
        return a.name.localeCompare(b.name, 'es', { sensitivity: 'base' });
      });

    const exactExists =
      Boolean(lowQ) && allTags.some((tg) => tg.name.trim().toLowerCase() === lowQ);
    const canCreate = Boolean(rawQ) && !exactExists;

    const visibleItems = filtered.map((tag) => ({ kind: 'tag', tag }));
    if (canCreate) {
      visibleItems.push({ kind: 'create', name: rawQ });
    }
    cuTagMenuState.visibleItems = visibleItems;
    if (cuTagMenuState.highlightIdx >= visibleItems.length) {
      cuTagMenuState.highlightIdx = Math.max(0, visibleItems.length - 1);
    }

    if (filtered.length === 0) {
      if (cuTagMenuState.loading) {
        cuTagPopListEl.innerHTML = `<div class="mdv-cu-tag-empty">Cargando etiquetas del Space…</div>`;
      } else if (!canCreate) {
        cuTagPopListEl.innerHTML = `<div class="mdv-cu-tag-empty">Escribe un nombre para crear una etiqueta nueva.</div>`;
      } else {
        cuTagPopListEl.innerHTML = `<div class="mdv-cu-tag-empty">No existe «${escapeHtmlText(rawQ)}» en este Space.</div>`;
      }
    } else {
      cuTagPopListEl.innerHTML = filtered
        .map((tg, idx) => {
          const isAssigned = assignedSet.has(tg.name.toLowerCase());
          const isHi = idx === cuTagMenuState.highlightIdx;
          const color =
            sanitizeCssColor(tg.bgColor) || sanitizeCssColor(tg.fgColor) || '#64748b';
          return `<button type="button" class="mdv-cu-tag-option${isAssigned ? ' is-assigned' : ''}${isHi ? ' is-highlighted' : ''}" style="--cu-tag-color:${escapeHtmlAttr(color)}" data-cu-tag-opt-idx="${idx}">
            <span class="mdv-cu-tag-option-swatch" aria-hidden="true"></span>
            <span class="mdv-cu-tag-option-name">${escapeHtmlText(tg.name)}</span>
            <span class="mdv-cu-tag-option-check">${isAssigned ? '✓' : ''}</span>
          </button>`;
        })
        .join('');
    }

    if (canCreate) {
      const createIdx = visibleItems.length - 1;
      const isCreateHi = cuTagMenuState.highlightIdx === createIdx;
      const selColor = cuTagMenuState.selectedColor || CU_NEW_TAG_COLORS[3];
      cuTagPopCreateBoxEl.hidden = false;
      cuTagPopCreateBoxEl.innerHTML = `
        <button type="button" class="mdv-cu-tag-option${isCreateHi ? ' is-highlighted' : ''}" style="--cu-tag-color:${escapeHtmlAttr(selColor)}" data-cu-tag-create-now="1">
          <span class="mdv-cu-tag-option-swatch" aria-hidden="true"></span>
          <span class="mdv-cu-tag-option-name">+ Crear etiqueta «<strong>${escapeHtmlText(rawQ)}</strong>»</span>
        </button>
        <div class="mdv-cu-tag-palette" role="radiogroup" aria-label="Color de nueva etiqueta">
          <span class="mdv-cu-tag-palette-label">Color:</span>
          ${CU_NEW_TAG_COLORS.map(
            (hex) =>
              `<button type="button" class="mdv-cu-tag-color-btn${hex === selColor ? ' is-selected' : ''}" style="background:${hex}" data-cu-tag-pick-color="${hex}" title="Color ${hex}" aria-label="Color ${hex}"></button>`
          ).join('')}
        </div>`;
    } else {
      cuTagPopCreateBoxEl.hidden = true;
      cuTagPopCreateBoxEl.innerHTML = '';
    }
  }

  function ensureClickUpTagPopoverDom() {
    if (cuTagPopoverEl) return cuTagPopoverEl;
    const pop = document.createElement('div');
    pop.id = 'mdv-cu-tag-popover';
    pop.className = 'mdv-cu-tag-popover';
    pop.hidden = true;
    pop.innerHTML = `
      <div class="mdv-pop-head">
        <span data-cu-tag-pop-title>Etiquetas</span>
        <button type="button" class="mdv-pane-btn" data-cu-tag-pop-refresh title="Actualizar etiquetas del Space">↻</button>
      </div>
      <div class="mdv-cu-tag-pop-head">
        <input type="text" class="mdv-cu-tag-pop-input" placeholder="Buscar o crear etiqueta..." autocomplete="off" spellcheck="false" />
      </div>
      <div class="mdv-cu-tag-pop-list"></div>
      <div class="mdv-cu-tag-create-box" hidden></div>`;
    document.body.appendChild(pop);

    cuTagPopInputEl = pop.querySelector('.mdv-cu-tag-pop-input');
    cuTagPopListEl = pop.querySelector('.mdv-cu-tag-pop-list');
    cuTagPopCreateBoxEl = pop.querySelector('.mdv-cu-tag-create-box');

    cuTagPopInputEl.addEventListener('input', () => {
      cuTagMenuState.query = cuTagPopInputEl.value;
      cuTagMenuState.highlightIdx = 0;
      renderClickUpTagPopoverList();
      positionClickUpTagPopover();
    });

    cuTagPopInputEl.addEventListener('keydown', (ev) => {
      ev.stopPropagation();
      const total = cuTagMenuState.visibleItems.length;
      const kLow = ev.key ? ev.key.toLowerCase() : '';
      if (
        ev.key === 'ArrowDown' ||
        (ev.ctrlKey && !ev.altKey && !ev.metaKey && (kLow === 'j' || kLow === 'n'))
      ) {
        ev.preventDefault();
        if (total > 0) {
          cuTagMenuState.highlightIdx = (cuTagMenuState.highlightIdx + 1) % total;
          renderClickUpTagPopoverList();
          cuTagPopoverEl
            ?.querySelector('.mdv-cu-tag-option.is-highlighted')
            ?.scrollIntoView({ block: 'nearest' });
        }
        return;
      }
      if (
        ev.key === 'ArrowUp' ||
        (ev.ctrlKey && !ev.altKey && !ev.metaKey && (kLow === 'k' || kLow === 'p'))
      ) {
        ev.preventDefault();
        if (total > 0) {
          cuTagMenuState.highlightIdx = (cuTagMenuState.highlightIdx - 1 + total) % total;
          renderClickUpTagPopoverList();
          cuTagPopoverEl
            ?.querySelector('.mdv-cu-tag-option.is-highlighted')
            ?.scrollIntoView({ block: 'nearest' });
        }
        return;
      }
      if (ev.key === 'Enter') {
        ev.preventDefault();
        activateHighlightedClickUpTagItem();
        return;
      }
      if (ev.key === 'Escape') {
        ev.preventDefault();
        closeClickUpTagPopover({ restoreTerminalFocus: focusZone === 'terminal' });
      }
    });

    pop.addEventListener('mousedown', (ev) => {
      if (!ev.target.closest('input')) {
        ev.preventDefault();
      }
    });

    pop.addEventListener('click', async (ev) => {
      ev.stopPropagation();
      const refreshBtn = ev.target.closest('[data-cu-tag-pop-refresh]');
      if (refreshBtn) {
        ev.preventDefault();
        if (cuTagMenuState.spaceId) {
          cuTagMenuState.loading = true;
          renderClickUpTagPopoverList();
          await fetchSpaceTagsForClickUpSpace(cuTagMenuState.spaceId, { refresh: true });
          cuTagMenuState.loading = false;
          renderClickUpTagPopoverList();
          positionClickUpTagPopover();
        }
        cuTagPopInputEl?.focus();
        return;
      }

      const colorBtn = ev.target.closest('[data-cu-tag-pick-color]');
      if (colorBtn) {
        ev.preventDefault();
        const hex = colorBtn.getAttribute('data-cu-tag-pick-color');
        if (hex) {
          cuTagMenuState.selectedColor = hex;
          renderClickUpTagPopoverList();
        }
        cuTagPopInputEl?.focus();
        return;
      }

      const createBtn = ev.target.closest('[data-cu-tag-create-now]');
      if (createBtn) {
        ev.preventDefault();
        const task = findClickUpTaskById(cuTagMenuState.taskId);
        const rawQ = String(cuTagMenuState.query || '').trim();
        if (task && rawQ) {
          await addTagToClickUpTask(
            task,
            {
              name: rawQ,
              bgColor: cuTagMenuState.selectedColor,
              fgColor: '#ffffff'
            },
            { createInSpace: true }
          );
        }
        cuTagPopInputEl?.focus();
        return;
      }

      const optBtn = ev.target.closest('[data-cu-tag-opt-idx]');
      if (optBtn) {
        ev.preventDefault();
        const idx = Number(optBtn.getAttribute('data-cu-tag-opt-idx'));
        if (Number.isInteger(idx) && idx >= 0 && idx < cuTagMenuState.visibleItems.length) {
          cuTagMenuState.highlightIdx = idx;
          activateHighlightedClickUpTagItem();
        }
        cuTagPopInputEl?.focus();
      }
    });

    document.addEventListener('mousedown', (ev) => {
      if (!isCuTagMenuOpen()) return;
      if (cuTagPopoverEl.contains(ev.target)) return;
      if (cuTagMenuState.anchorEl && cuTagMenuState.anchorEl.contains(ev.target)) return;
      closeClickUpTagPopover({ restoreTerminalFocus: false });
    });

    window.addEventListener(
      'scroll',
      (ev) => {
        if (!isCuTagMenuOpen()) return;
        if (cuTagPopoverEl && cuTagPopoverEl.contains(ev.target)) return;
        closeClickUpTagPopover({ restoreTerminalFocus: false });
      },
      true
    );

    window.addEventListener('resize', () => {
      if (isCuTagMenuOpen()) {
        closeClickUpTagPopover({ restoreTerminalFocus: false });
      }
    });

    cuTagPopoverEl = pop;
    return pop;
  }

  async function toggleClickUpTagPopover(taskId, anchorBtn) {
    if (!taskId || !anchorBtn) return;
    if (isCuTagMenuOpen() && cuTagMenuState.taskId === taskId) {
      closeClickUpTagPopover({ restoreTerminalFocus: false });
      return;
    }

    const task = findClickUpTaskById(taskId);
    if (!task) return;

    closeClickUpTagPopover({ restoreTerminalFocus: false });
    closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });
    closeWslMenu({ restoreTerminalFocus: false });
    closeIbxMenu({ restoreTerminalFocus: false });
    closeTermMoreMenu({ restoreTerminalFocus: false });
    closeHomeMenu({ restoreTerminalFocus: false });
    closeSettingsMenu({ restoreTerminalFocus: false });

    const pop = ensureClickUpTagPopoverDom();
    const code = task.customId || `#${task.id}`;
    const titleEl = pop.querySelector('[data-cu-tag-pop-title]');
    if (titleEl) {
      titleEl.textContent = `Etiquetas · ${code}`;
    }

    cuTagMenuState.open = true;
    cuTagMenuState.taskId = taskId;
    cuTagMenuState.spaceId = String(task.spaceId || '').trim();
    cuTagMenuState.anchorEl = anchorBtn;
    cuTagMenuState.query = '';
    cuTagMenuState.highlightIdx = 0;
    cuTagMenuState.loading = Boolean(
      cuTagMenuState.spaceId && !cuState.spaceTagsBySpaceId.has(cuTagMenuState.spaceId)
    );
    anchorBtn.classList.add('is-open');
    anchorBtn.setAttribute('aria-expanded', 'true');

    if (cuTagPopInputEl) {
      cuTagPopInputEl.value = '';
    }
    renderClickUpTagPopoverList();
    pop.hidden = false;
    positionClickUpTagPopover();
    requestAnimationFrame(() => cuTagPopInputEl?.focus());

    if (cuTagMenuState.spaceId) {
      await fetchSpaceTagsForClickUpSpace(cuTagMenuState.spaceId, { refresh: false });
      if (cuTagMenuState.open && cuTagMenuState.taskId === taskId) {
        cuTagMenuState.loading = false;
        renderClickUpTagPopoverList();
        positionClickUpTagPopover();
      }
    }
  }

  function isEphemeralClaudeCwd(rawPath) {
    const norm = String(rawPath || '').trim().replace(/\\/g, '/').toLowerCase();
    if (!norm) return false;
    return (
      norm.includes('/.claude-empty-') ||
      norm.startsWith('.claude-empty-') ||
      norm.includes('/.claude/shell-snapshots') ||
      norm.includes('/claude-empty-')
    );
  }

  function resumeTaskClaudeSession(task, session) {
    if (!task?.id || !session?.sessionId) return;
    const rawSid = String(session.sessionId).trim();
    if (!/^[A-Za-z0-9._-]+$/.test(rawSid)) {
      showToast('ID de sesión de Claude inválido');
      return;
    }
    closeTaskClaudeSessionsMenu({ restoreTerminalFocus: false });

    const code = task.customId || `#${task.id}`;
    const fallbackSpec = resolveTaskTerminalSpawnSpec();
    const cleanSessionCwd =
      session.cwd && !isEphemeralClaudeCwd(session.cwd) ? String(session.cwd).trim() : '';
    const targetCwd = cleanSessionCwd || fallbackSpec.cwd;
    const targetWsl = session.wslDistro || fallbackSpec.wslDistro;
    const resumeCmd = `claude --resume "${rawSid}"`;

    // 1. If a terminal is already running this exact Claude session, reveal/focus & promote it!
    for (const p of termPanes.values()) {
      if (
        p.resumedClaudeSessionId === rawSid &&
        (p.claudeActive || p.claudeState !== 'none' || p.pendingAutoResumeClaude)
      ) {
        if (!p.taskMeta && !p.worktreeMeta) {
          associateExistingPaneWithTask(p, task);
        }
        cuState.pinnedTasks.set(task.id, task);
        reconcilePrimaryTaskTerminal(task.id, { preferredPaneId: p.id });
        if (p.tabId && p.tabId !== activeWorkspaceTabId) {
          switchWorkspaceTab(p.tabId, { focus: false, announce: false });
        }
        if (p.isHidden) {
          showTerminalPane(p.id);
        } else {
          clearZoomedTerminalPane({ fit: false });
          p.ensureHealthyConnection?.({ afterWake: false });
          setFocusZone('terminal', p.id, false);
          requestAnimationFrame(() => {
            fitAllTerminals(false, { repaint: true });
          });
        }
        syncTaskCardAfterTermChange(task.id);
        scheduleSaveWorkspaceState();
        showToast(`Sesión activa: ${session.title || rawSid.slice(0, 8)}`);
        return;
      }
    }

    // 2. If the task's primary terminal is idle at a compatible local/WSL shell prompt, reuse it cleanly!
    const existingPane = findExistingPaneForTask(task);
    const sameWsl =
      !targetWsl ||
      !existingPane?.wslDistro ||
      existingPane.wslDistro.toLowerCase() === targetWsl.toLowerCase();
    const sameCwd =
      !cleanSessionCwd ||
      normalizeComparablePath(existingPane?.liveCwd || existingPane?.cwd) ===
        normalizeComparablePath(cleanSessionCwd);

    if (
      existingPane &&
      !existingPane.worktreeMeta &&
      !existingPane.dedicatedInstabox &&
      !existingPane.instabox &&
      !existingPane.claudeActive &&
      existingPane.claudeState === 'none' &&
      !existingPane.pendingAutoResumeClaude &&
      sameWsl
    ) {
      existingPane.resumedClaudeSessionId = rawSid;
      cuState.pinnedTasks.set(task.id, task);
      reconcilePrimaryTaskTerminal(task.id, { preferredPaneId: existingPane.id });
      if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      }
      if (existingPane.isHidden) {
        showTerminalPane(existingPane.id);
      } else {
        clearZoomedTerminalPane({ fit: false });
        existingPane.ensureHealthyConnection?.({ afterWake: false });
        setFocusZone('terminal', existingPane.id, false);
        requestAnimationFrame(() => {
          fitAllTerminals(false, { repaint: true });
        });
      }
      if (!sameCwd && cleanSessionCwd && !cleanSessionCwd.startsWith('\\\\')) {
        const quotedDir = `'${cleanSessionCwd.replace(/'/g, `'\\''`)}'`;
        existingPane.runShellCommand(`cd -- ${quotedDir} && ${resumeCmd}`);
      } else {
        existingPane.runShellCommand(resumeCmd);
      }
      syncTaskCardAfterTermChange(task.id);
      scheduleSaveWorkspaceState();
      scheduleRefreshTaskWorktrees(25, { force: true });
      showToast(`Claude --resume: ${session.title || rawSid.slice(0, 8)}`);
      return;
    }

    // 2b. If there is only a single untouched default shell terminal open, reuse it instead of splitting!
    const pristinePane = findPristineIdleDefaultPane(targetWsl);
    if (pristinePane) {
      associateExistingPaneWithTask(pristinePane, task);
      pristinePane.resumedClaudeSessionId = rawSid;
      setFocusZone('terminal', pristinePane.id, false);
      const pristineSameCwd =
        !cleanSessionCwd ||
        normalizeComparablePath(pristinePane.liveCwd || pristinePane.cwd) ===
          normalizeComparablePath(cleanSessionCwd);
      if (!pristineSameCwd && cleanSessionCwd && !cleanSessionCwd.startsWith('\\\\')) {
        const quotedDir = `'${cleanSessionCwd.replace(/'/g, `'\\''`)}'`;
        pristinePane.runShellCommand(`cd -- ${quotedDir} && ${resumeCmd}`);
      } else {
        pristinePane.runShellCommand(resumeCmd);
      }
      scheduleSaveWorkspaceState();
      scheduleRefreshTaskWorktrees(25, { force: true });
      showToast(`Claude --resume: ${session.title || rawSid.slice(0, 8)}`);
      return;
    }

    // 3. Otherwise open a new terminal for the restored chat and promote it as the task's primary terminal!
    const newPane = createTerminalPane({
      cwd: targetCwd,
      explicitCwd: Boolean(cleanSessionCwd),
      wslDistro: targetWsl,
      taskMeta: {
        id: task.id,
        code,
        name: task.name || code,
        url: task.url || '',
        status: task.status || '',
        statusColor: task.statusColor || ''
      }
    });
    newPane.resumedClaudeSessionId = rawSid;

    taskTerminals.set(task.id, newPane.id);
    cuState.pinnedTasks.set(task.id, task);
    mountAndBootTaskPane(newPane, resumeCmd);
    syncTaskCardAfterTermChange(task.id);
    scheduleSaveWorkspaceState();
    scheduleRefreshTaskWorktrees(25, { force: true });
    showToast(`Claude --resume: ${session.title || rawSid.slice(0, 8)}`);
  }

  function applyPaneTaskBadgeColor(pane) {
    const badgeEl = pane?.section?.querySelector('[data-pane-task-badge]');
    if (!badgeEl) return;
    const color = sanitizeCssColor(pane.taskMeta?.statusColor);
    const statusTxt = pane.taskMeta?.status || '';
    const hasTaskLink = Boolean(pane.taskMeta?.url || pane.taskMeta?.id || pane.worktreeMeta?.taskId);
    badgeEl.classList.toggle('is-clickable', hasTaskLink);
    if (color) {
      badgeEl.style.setProperty('--task-status-color', color);
      badgeEl.setAttribute('data-has-status-color', '1');
    } else {
      badgeEl.style.removeProperty('--task-status-color');
      badgeEl.removeAttribute('data-has-status-color');
    }
    if (pane.worktreeMeta) {
      const baseTip = pane.worktreeMeta.path || '';
      const coreTip = statusTxt ? `${statusTxt} · ${baseTip}` : baseTip;
      badgeEl.title = hasTaskLink ? `${coreTip} — clic para abrir tarea en ClickUp` : coreTip;
    } else if (statusTxt) {
      badgeEl.title = `Estado en ClickUp: ${statusTxt} — clic para abrir tarea en ClickUp`;
    }
  }

  function syncAllTerminalTaskStatusColors() {
    const knownById = new Map();
    for (const t of getMergedAllKnownTasks()) {
      if (t?.id) knownById.set(t.id, t);
    }
    let changed = false;
    for (const pane of termPanes.values()) {
      const tid = pane.taskMeta?.id;
      if (!tid) continue;
      const task = knownById.get(tid);
      if (task) {
        const nextStatus = task.status || '';
        const nextColor = task.statusColor || '';
        const nextUrl = task.url || pane.taskMeta.url || '';
        if (
          pane.taskMeta.status !== nextStatus ||
          pane.taskMeta.statusColor !== nextColor ||
          pane.taskMeta.url !== nextUrl
        ) {
          pane.taskMeta = {
            ...pane.taskMeta,
            status: nextStatus,
            statusColor: nextColor,
            url: nextUrl
          };
          changed = true;
        }
      }
      applyPaneTaskBadgeColor(pane);
    }
    if (changed) {
      scheduleSaveWorkspaceState();
    }
  }

  function syncClickUpSearchClearBtn() {
    if (!cuSearchClearBtn) return;
    cuSearchClearBtn.hidden = !(cuSearchInput && cuSearchInput.value.length > 0);
  }

  function clearClickUpSearch({ focusInput = true } = {}) {
    if (!cuSearchInput) return;
    clearTimeout(cuLookupTimer);
    cuSearchInput.value = '';
    cuState.lastLookupKey = '';
    cuState.selectedIdx = -1;
    syncClickUpSearchClearBtn();
    renderClickUpTasksList();
    if (focusInput) {
      cuSearchInput.focus();
    }
  }

  const OPEN_CU_TERMS_GROUP_KEY = '__open_terms__';

  function getClickUpTaskRenderGroupKey(task) {
    if (taskHasOpenTerminal(task)) return OPEN_CU_TERMS_GROUP_KEY;
    if (cuState.groupBy === 'assignee') {
      return `assignee:${getClickUpTaskAssigneeInfo(task).key}`;
    }
    if (cuState.groupBy === 'creator') {
      return `creator:${getClickUpTaskCreatorInfo(task).key}`;
    }
    return `status:${cleanStatusCore(task?.status)}`;
  }

  function persistCollapsedClickUpGroups() {
    try {
      localStorage.setItem(
        'mdv-cu-collapsed-groups',
        JSON.stringify(Array.from(cuState.collapsedGroups))
      );
    } catch {}
  }

  function toggleClickUpGroupCollapsed(groupKey) {
    if (!groupKey) return false;
    const prevSelectedId =
      cuTaskListEl?.querySelector('.mdv-cu-task-item.is-selected')?.getAttribute('data-cu-task-id') ||
      null;
    let nowCollapsed = false;
    if (cuState.collapsedGroups.has(groupKey)) {
      cuState.collapsedGroups.delete(groupKey);
      nowCollapsed = false;
    } else {
      cuState.collapsedGroups.add(groupKey);
      nowCollapsed = true;
    }
    persistCollapsedClickUpGroups();
    if (prevSelectedId) {
      const nextVisible = getFilteredClickUpTasks().filter(
        (t) => !cuState.collapsedGroups.has(getClickUpTaskRenderGroupKey(t))
      );
      cuState.selectedIdx = nextVisible.findIndex((t) => t.id === prevSelectedId);
    } else {
      cuState.selectedIdx = -1;
    }
    renderClickUpTasksList();
    return nowCollapsed;
  }

  function renderClickUpTasksList() {
    syncClickUpSearchClearBtn();
    syncAllTerminalTaskStatusColors();
    if (!cuTaskListEl) return;
    syncClickUpAreaSelectOptions();
    if (cuGroupSelect) cuGroupSelect.value = cuState.groupBy || 'status';
    cuGroupCombobox?.syncFromSelect();
    renderClickUpAssigneeTabs();
    const activeTasks = getActivePipelineTasks();
    const filtered = getFilteredClickUpTasks();

    if (cuCountChipEl) {
      cuCountChipEl.textContent = String(activeTasks.length);
      cuCountChipEl.hidden = !cuState.connected;
    }

    if (cuEmptyEl) {
      if (cuState.lookupLoading && filtered.length === 0) {
        cuEmptyEl.textContent = 'Buscando tarea por ID en ClickUp...';
        cuEmptyEl.hidden = false;
      } else {
        cuEmptyEl.textContent = 'No se encontraron tareas con este filtro (pega un ID y pulsa Enter para buscar en ClickUp).';
        cuEmptyEl.hidden = cuState.loading || filtered.length > 0;
      }
    }
    if (cuMoreWrapEl) {
      cuMoreWrapEl.hidden = !cuState.hasMore || Boolean(cuSearchInput?.value?.trim());
    }

    // Count tasks per active grouping (open terminals always pinned to top, regardless of grouping!)
    const groupMode = cuState.groupBy;
    const groupCounts = new Map();
    let visibleCount = 0;
    for (const t of filtered) {
      const gk = getClickUpTaskRenderGroupKey(t);
      groupCounts.set(gk, (groupCounts.get(gk) || 0) + 1);
      if (!cuState.collapsedGroups.has(gk)) {
        visibleCount++;
      }
    }

    if (cuState.selectedIdx >= visibleCount) {
      cuState.selectedIdx = visibleCount - 1;
    }

    let lastGroupKey = null;
    let visibleIdx = 0;
    const focusedTaskId = getActiveTerminalTaskId();
    const zoneIsTerm = focusZone === 'terminal';
    const htmlParts = [];
    const chevronSvg = `<svg class="mdv-cu-group-chevron" viewBox="0 0 12 12" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 4.25 6 7.75l3.5-3.5"/></svg>`;

    filtered.forEach((t) => {
      const gKey = getClickUpTaskRenderGroupKey(t);
      const isCollapsed = cuState.collapsedGroups.has(gKey);
      if (gKey !== lastGroupKey) {
        lastGroupKey = gKey;
        const collapsedCls = isCollapsed ? ' is-collapsed' : '';
        const toggleTitle = isCollapsed
          ? 'Clic para mostrar tareas del grupo'
          : 'Clic para colapsar tareas del grupo';
        const commonAttrs = `data-cu-toggle-group="${escapeHtmlAttr(gKey)}" role="button" tabindex="0" aria-expanded="${isCollapsed ? 'false' : 'true'}" title="${toggleTitle}"`;
        if (gKey === OPEN_CU_TERMS_GROUP_KEY) {
          htmlParts.push(`
          <li class="mdv-cu-status-group is-open-terms-group${collapsedCls}" ${commonAttrs}>
            ${chevronSvg}
            <span class="mdv-cu-term-group-glyph">&gt;_</span>
            <span class="mdv-cu-status-group-label">Terminales abiertas</span>
            <span class="mdv-cu-status-group-count">${groupCounts.get(gKey) || 0}</span>
          </li>`);
        } else if (groupMode === 'assignee' || groupMode === 'creator') {
          const uInfo =
            groupMode === 'assignee'
              ? getClickUpTaskAssigneeInfo(t)
              : getClickUpTaskCreatorInfo(t);
          const avatarStyle = uInfo.color
            ? ` style="--creator-color:${escapeHtmlAttr(uInfo.color)}" data-has-creator-color="1"`
            : '';
          const kindCls = groupMode === 'assignee' ? 'is-assignee-group' : 'is-creator-group';
          htmlParts.push(`
          <li class="mdv-cu-status-group ${kindCls}${collapsedCls}" ${commonAttrs}>
            ${chevronSvg}
            <span class="mdv-cu-creator-group-avatar"${avatarStyle}>${escapeHtmlText(uInfo.initials)}</span>
            <span class="mdv-cu-status-group-label">${escapeHtmlText(uInfo.name)}</span>
            <span class="mdv-cu-status-group-count">${groupCounts.get(gKey) || 0}</span>
          </li>`);
        } else {
          htmlParts.push(`
          <li class="mdv-cu-status-group${collapsedCls}" ${commonAttrs}>
            ${chevronSvg}
            <span class="mdv-cu-status-dot" style="background:${escapeHtmlText(t.statusColor || '#64748b')}"></span>
            <span class="mdv-cu-status-group-label">${escapeHtmlText(t.status)}</span>
            <span class="mdv-cu-status-group-count">${groupCounts.get(gKey) || 0}</span>
          </li>`);
        }
      }

      if (isCollapsed) return;
      const cardIdx = visibleIdx++;

      const badgeCode = t.customId || `#${t.id}`;
      const crumb = [t.folderName, t.listName].filter(Boolean).join(' / ');
      const updated = formatRelativeUpdated(t.dateUpdated);
      const prioHtml = t.priority
        ? `<span class="mdv-cu-priority" style="color:${escapeHtmlText(t.priorityColor || 'var(--text-muted)')}">⚑ ${escapeHtmlText(t.priority)}</span>`
        : '';
      const assigneesHtml = (t.assignees || [])
        .slice(0, 4)
        .map(
          (a) =>
            `<span class="mdv-cu-avatar" title="${escapeHtmlText(a.name)}">${escapeHtmlText(a.initials)}</span>`
        )
        .join('');
      const areasHtml = (t.areas || [])
        .slice(0, 2)
        .map((areaName) => {
          const meta = CU_AREA_META[areaName];
          const dotColor = meta?.color || '#64748b';
          const shortLbl = meta?.shortLabel || areaName;
          return `<span class="mdv-cu-area-tag" title="${escapeHtmlText(areaName)}"><span class="mdv-cu-area-tag-dot" style="background:${dotColor}"></span><span>${escapeHtmlText(shortLbl)}</span></span>`;
        })
        .join('');

      const paneId = taskTerminals.get(t.id);
      const termPane = paneId ? termPanes.get(paneId) : null;
      const hasTerm = Boolean(termPane);
      const spec = getTaskTermVisualSpec(termPane);
      const termCardCls = spec.cardCls ? ` ${spec.cardCls}` : '';
      let termBadgeHtml = `<span class="mdv-cu-term-badge ${spec.badgeCls}" title="${escapeHtmlText(spec.title)}">${escapeHtmlText(spec.label)}</span>`;
      if (hasTerm) {
        termBadgeHtml = `
          <span class="mdv-cu-term-badge ${spec.badgeCls}" title="${escapeHtmlText(spec.title)}">
            <span class="mdv-cu-term-dot"></span>
            <span>${escapeHtmlText(spec.label)}</span>
          </span>
          <button type="button" class="mdv-cu-term-kill" data-cu-kill-term="${escapeHtmlText(t.id)}" title="Cerrar y terminar proceso del terminal">✕</button>`;
      }

      const closeCode = resolveTaskCloseCode(t);
      const sessionsBtnHtml = renderTaskClaudeSessionsBtnHtml(t.id);
      const prRowsHtml = renderTaskPrsHtml(t.id);
      const isSel = cardIdx === cuState.selectedIdx;
      const isTermFocused = Boolean(focusedTaskId && t.id === focusedTaskId);
      const focusCardCls = isTermFocused
        ? ` is-term-focused${zoneIsTerm ? ' is-term-zone-live' : ''}`
        : '';
      htmlParts.push(`
        <li class="mdv-cu-task-item${isSel ? ' is-selected' : ''}${termCardCls}${focusCardCls}" data-cu-idx="${cardIdx}" data-cu-task-id="${escapeHtmlText(t.id)}" data-cu-has-term="${hasTerm ? '1' : '0'}" data-cu-url="${escapeHtmlText(t.url)}">
          <div class="mdv-cu-task-top">
            <span class="mdv-cu-status-pill">
              <span class="mdv-cu-status-dot" style="background:${escapeHtmlText(t.statusColor || '#64748b')}"></span>
              <span>${escapeHtmlText(t.status)}</span>
            </span>
            <button type="button" class="mdv-cu-task-id" data-cu-copy-id="${escapeHtmlText(t.customId || t.id)}" title="Clic para copiar ID">${escapeHtmlText(badgeCode)}</button>
            <span class="mdv-cu-focus-pill" data-cu-focus-pill${isTermFocused ? '' : ' hidden'} title="El terminal de esta tarea está actualmente en foco">◉ En foco</span>
            <div class="mdv-cu-term-wrap">
              ${sessionsBtnHtml}
              <button type="button" class="mdv-cu-claude-btn" data-cu-close-task="${escapeHtmlText(t.id)}" title="Abrir Claude en terminal con: /close-task ${escapeHtmlText(closeCode)}">✦ /close-task</button>
              ${termBadgeHtml}
              <button type="button" class="mdv-pane-btn mdv-cu-open-btn" data-cu-open-url="${escapeHtmlText(t.url)}" title="Abrir tarea en ClickUp">↗</button>
            </div>
          </div>
          <div class="mdv-cu-task-title">${escapeHtmlText(t.name)}</div>
          ${renderClickUpTaskTagsRowHtml(t)}
          <div class="mdv-cu-pr-slot" data-cu-pr-slot${prRowsHtml ? '' : ' hidden'}>${prRowsHtml}</div>
          <div class="mdv-cu-task-meta">
            ${areasHtml}
            ${crumb ? `<span class="mdv-cu-list-crumb" title="${escapeHtmlText(crumb)}">${escapeHtmlText(crumb)}</span>` : ''}
            ${prioHtml}
            ${updated ? `<span>${escapeHtmlText(updated)}</span>` : ''}
            ${assigneesHtml ? `<span class="mdv-cu-assignees">${assigneesHtml}</span>` : ''}
          </div>
        </li>`);
    });

    cuTaskListEl.innerHTML = htmlParts.join('');
  }

  function moveClickUpSelection(delta) {
    if (!cuTaskListEl) return;
    const items = Array.from(cuTaskListEl.querySelectorAll('.mdv-cu-task-item'));
    if (!items.length) return;
    if (cuState.selectedIdx < 0) {
      cuState.selectedIdx = 0;
    } else {
      cuState.selectedIdx = Math.min(items.length - 1, Math.max(0, cuState.selectedIdx + delta));
    }
    items.forEach((li, i) => li.classList.toggle('is-selected', i === cuState.selectedIdx));
    items[cuState.selectedIdx]?.scrollIntoView({ block: 'nearest' });
  }

  function toggleSelectedClickUpTaskTerminal() {
    let sel = cuTaskListEl?.querySelector('.mdv-cu-task-item.is-selected');
    if (!sel) {
      moveClickUpSelection(0);
      sel = cuTaskListEl?.querySelector('.mdv-cu-task-item.is-selected');
    }
    const taskId = sel?.getAttribute('data-cu-task-id');
    const task = findClickUpTaskById(taskId);
    if (task) toggleTaskTerminal(task);
  }

  function openSelectedClickUpTask() {
    let sel = cuTaskListEl?.querySelector('.mdv-cu-task-item.is-selected');
    if (!sel) {
      moveClickUpSelection(0);
      sel = cuTaskListEl?.querySelector('.mdv-cu-task-item.is-selected');
    }
    const url = sel?.getAttribute('data-cu-url');
    if (url) openExternalUrl(url);
  }

  async function refreshPinnedTasksSilently(alreadyFreshIds = new Set()) {
    const candidateIds = new Set([
      ...cuState.pinnedTasks.keys(),
      ...taskTerminals.keys()
    ]);
    const idsToLookup = Array.from(candidateIds)
      .filter((tid) => tid && !isNonClickUpItemKey(tid) && !alreadyFreshIds.has(tid))
      .slice(0, 8);
    if (!idsToLookup.length) return;
    await Promise.allSettled(
      idsToLookup.map(async (tid) => {
        const cur = cuState.pinnedTasks.get(tid);
        const termPaneId = taskTerminals.get(tid);
        const termPane = termPaneId ? termPanes.get(termPaneId) : null;
        const queryKey = cur?.customId || termPane?.taskMeta?.code?.replace(/^#/, '') || tid;
        const params = new URLSearchParams({ q: queryKey });
        if (cuState.selectedTeamId) params.set('teamId', cuState.selectedTeamId);
        const res = await fetch(`/api/clickup/task-lookup?${params.toString()}`, { cache: 'no-store' });
        const data = await res.json().catch(() => ({}));
        if (res.ok && data.found && data.task?.id) {
          cuState.pinnedTasks.set(data.task.id, data.task);
        }
      })
    );
  }

  async function loadClickUpTasks({
    reset = true,
    refreshMeta = false,
    silent = false,
    refreshPrs = false
  } = {}) {
    if (cuState.loading) return;
    cuState.loading = true;
    if (!silent && cuTasksErrorEl) cuTasksErrorEl.hidden = true;

    const prevSelectedTaskId = silent
      ? cuTaskListEl
          ?.querySelector('.mdv-cu-task-item.is-selected')
          ?.getAttribute('data-cu-task-id') || null
      : null;

    if (reset && !silent) {
      cuState.tasks = [];
      cuState.selectedIdx = -1;
      if (cuLoadingEl) cuLoadingEl.hidden = false;
      if (cuEmptyEl) cuEmptyEl.hidden = true;
      renderClickUpTasksList();
    }

    let fetchSucceeded = false;
    try {
      const params = new URLSearchParams();
      if (!reset) params.set('page', String(cuState.page + 1));
      if (cuState.selectedTeamId) params.set('teamId', cuState.selectedTeamId);
      if (refreshMeta) params.set('refreshMeta', 'true');

      const res = await fetch(`/api/clickup/tasks?${params.toString()}`, { cache: 'no-store' });
      const data = await res.json().catch(() => ({}));

      if (!res.ok) {
        if (data.unauthorized || res.status === 401) {
          cuState.connected = false;
          cuState.showingSettings = false;
          renderClickUpViewMode();
          if (cuAuthErrorEl) {
            cuAuthErrorEl.textContent = data.error || 'Sesión expirada. Reconecta tu cuenta.';
            cuAuthErrorEl.hidden = false;
          }
          return;
        }
        if (!silent && cuTasksErrorEl) {
          cuTasksErrorEl.textContent = data.error || 'No se pudieron obtener las tareas de ClickUp.';
          cuTasksErrorEl.hidden = false;
        }
        return;
      }

      fetchSucceeded = true;
      if (cuTasksErrorEl) cuTasksErrorEl.hidden = true;
      cuState.connected = true;
      cuState.page = data.page || 0;
      cuState.hasMore = Boolean(data.hasMore);
      if (data.teamId) cuState.selectedTeamId = data.teamId;
      if (data.user?.id != null) cuState.currentUserId = data.user.id;

      if (cuTeamSelect && Array.isArray(data.teams)) {
        cuTeamSelect.innerHTML = data.teams
          .map(
            (tm) =>
              `<option value="${escapeHtmlText(tm.id)}"${tm.id === cuState.selectedTeamId ? ' selected' : ''}>${escapeHtmlText(tm.name)}</option>`
          )
          .join('');
        cuTeamSelect.hidden = data.teams.length === 0;
        cuTeamCombobox?.syncFromSelect();
      }

      if (cuUserBadgeEl) {
        cuUserBadgeEl.textContent = data.user?.username ? `@${data.user.username}` : '';
        cuUserBadgeEl.hidden = !data.user?.username;
      }

      const incoming = Array.isArray(data.tasks) ? data.tasks : [];
      cuState.tasks = reset ? incoming : [...cuState.tasks, ...incoming];
      if (reset) {
        await refreshPinnedTasksSilently(new Set(incoming.map((t) => t.id)));
      }

      if (silent && prevSelectedTaskId) {
        const nextVisible = getFilteredClickUpTasks().filter(
          (t) => !cuState.collapsedGroups.has(getClickUpTaskRenderGroupKey(t))
        );
        cuState.selectedIdx = nextVisible.findIndex((t) => t.id === prevSelectedTaskId);
      }
    } catch {
      if (!silent && cuTasksErrorEl) {
        cuTasksErrorEl.textContent = 'Error de conexión al consultar las tareas de ClickUp.';
        cuTasksErrorEl.hidden = false;
      }
    } finally {
      cuState.loading = false;
      if (cuLoadingEl) cuLoadingEl.hidden = true;
      if (!silent || fetchSucceeded) {
        renderClickUpViewMode();
        renderClickUpTasksList();
        const activePipeline = getActivePipelineTasks();
        fetchGitHubPrsForTasks(activePipeline, {
          refresh: Boolean(refreshMeta || refreshPrs)
        });
        fetchTaskClaudeSessions(activePipeline);
      }
    }
  }

  const CU_LIVE_RELOAD_MS = 30000;
  let cuLastPollAt = Date.now();

  async function runSilentClickUpLiveReload() {
    if (!cuState.connected || !cuState.loadedOnce || cuState.loading) return;
    if (document.visibilityState === 'hidden') return;
    cuLastPollAt = Date.now();
    await loadClickUpTasks({ reset: true, silent: true, refreshPrs: false });
  }

  setInterval(() => {
    runSilentClickUpLiveReload();
  }, CU_LIVE_RELOAD_MS);

  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && Date.now() - cuLastPollAt >= CU_LIVE_RELOAD_MS) {
      runSilentClickUpLiveReload();
    }
  });

  async function ensureClickUpBootstrapped() {
    if (cuState.loadedOnce) return;
    cuState.loadedOnce = true;
    renderClickUpViewMode();

    try {
      const res = await fetch('/api/clickup/status', { cache: 'no-store' });
      if (res.ok) {
        const st = await res.json();
        cuState.connected = Boolean(st.connected);
        cuState.hasSavedToken = Boolean(st.hasSavedToken);
        cuState.selectedTeamId = st.selectedTeamId || cuState.selectedTeamId;
      }
    } catch {}

    renderClickUpViewMode();
    const spec = resolveTaskTerminalSpawnSpec();
    requestPtyPrewarm(spec);
    if (cuState.connected) {
      await loadClickUpTasks({ reset: true });
    }
  }

  cuOpenAppsBtn?.addEventListener('click', () => {
    openExternalUrl('https://app.clickup.com/settings/apps');
  });

  async function submitClickUpToken() {
    if (cuAuthErrorEl) cuAuthErrorEl.hidden = true;
    const apiToken = (cuTokenInput?.value || '').trim();
    if (!apiToken && !cuState.hasSavedToken) {
      if (cuAuthErrorEl) {
        cuAuthErrorEl.textContent = 'Pega tu Personal API Token (pk_...) de ClickUp.';
        cuAuthErrorEl.hidden = false;
      }
      cuTokenInput?.focus();
      return;
    }

    if (cuConnectBtn) {
      cuConnectBtn.disabled = true;
      cuConnectBtn.textContent = 'Verificando...';
    }
    try {
      const res = await fetch('/api/clickup/connect', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ apiToken })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok) {
        if (cuAuthErrorEl) {
          cuAuthErrorEl.textContent = data.error || 'No se pudo validar el token en ClickUp.';
          cuAuthErrorEl.hidden = false;
        }
        return;
      }
      cuState.connected = true;
      cuState.hasSavedToken = true;
      cuState.showingSettings = false;
      if (data.selectedTeamId) cuState.selectedTeamId = data.selectedTeamId;
      if (cuTokenInput) cuTokenInput.value = '';
      renderClickUpViewMode();
      showToast('¡ClickUp conectado!');
      await loadClickUpTasks({ reset: true });
    } catch {
      if (cuAuthErrorEl) {
        cuAuthErrorEl.textContent = 'Error local al conectar con ClickUp.';
        cuAuthErrorEl.hidden = false;
      }
    } finally {
      if (cuConnectBtn) {
        cuConnectBtn.disabled = false;
        cuConnectBtn.textContent = 'Conectar cuenta';
      }
    }
  }

  cuConnectBtn?.addEventListener('click', submitClickUpToken);
  cuTokenInput?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      submitClickUpToken();
    }
  });

  cuSettingsBtn?.addEventListener('click', () => {
    cuState.showingSettings = !cuState.showingSettings;
    renderClickUpViewMode();
  });

  cuBackTasksBtn?.addEventListener('click', () => {
    cuState.showingSettings = false;
    renderClickUpViewMode();
  });

  cuDisconnectBtn?.addEventListener('click', async () => {
    await fetch('/api/clickup/disconnect', { method: 'POST' }).catch(() => {});
    cuState.connected = false;
    cuState.hasSavedToken = false;
    cuState.showingSettings = false;
    cuState.tasks = [];
    if (cuCountChipEl) cuCountChipEl.hidden = true;
    renderClickUpViewMode();
    renderClickUpTasksList();
    showToast('Cuenta de ClickUp desconectada');
  });

  cuRefreshBtn?.addEventListener('click', () => {
    if (cuState.connected) {
      cuState.showingSettings = false;
      renderClickUpViewMode();
      loadClickUpTasks({ reset: true, refreshMeta: true });
    } else {
      ensureClickUpBootstrapped();
    }
  });

  cuTeamSelect?.addEventListener('change', () => {
    cuState.selectedTeamId = cuTeamSelect.value;
    loadClickUpTasks({ reset: true });
  });

  function setClickUpGroupBy(mode, { announce = false } = {}) {
    const normalized =
      mode === 'assignee' || mode === 'creator' ? mode : 'status';
    if (cuState.groupBy === normalized) {
      if (cuGroupSelect) cuGroupSelect.value = normalized;
      cuGroupCombobox?.syncFromSelect();
      return;
    }
    cuState.groupBy = normalized;
    localStorage.setItem('mdv-cu-group-by', normalized);
    if (cuGroupSelect) cuGroupSelect.value = normalized;
    cuGroupCombobox?.syncFromSelect();
    cuState.selectedIdx = -1;
    renderClickUpTasksList();
    if (announce) {
      const label =
        normalized === 'assignee'
          ? 'Asignado'
          : normalized === 'creator'
            ? 'Creador'
            : 'Estado';
      showToast(`Agrupado por: ${label}`);
    }
  }

  function toggleClickUpGroupBy() {
    const next =
      cuState.groupBy === 'status'
        ? 'assignee'
        : cuState.groupBy === 'assignee'
          ? 'creator'
          : 'status';
    setClickUpGroupBy(next, { announce: true });
  }

  cuAreaSelect?.addEventListener('change', () => {
    cuState.areaFilter = cuAreaSelect.value || 'all';
    localStorage.setItem('mdv-cu-area', cuState.areaFilter);
    cuState.selectedIdx = -1;
    renderClickUpAssigneeTabs();
    renderClickUpTasksList();
  });

  cuGroupSelect?.addEventListener('change', () => {
    setClickUpGroupBy(cuGroupSelect.value, { announce: true });
  });

  cuAssigneeTabsEl?.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-cu-assignee]');
    if (!btn) return;
    const nextAssignee = btn.getAttribute('data-cu-assignee') || 'all';
    if (cuState.assigneeFilter === nextAssignee) return;
    cuState.assigneeFilter = nextAssignee;
    localStorage.setItem('mdv-cu-assignee', nextAssignee);
    cuState.selectedIdx = -1;
    renderClickUpAssigneeTabs();
    renderClickUpTasksList();
  });

  termNewDefaultBtn?.addEventListener('click', () => {
    splitTerminalPane(null, null);
  });

  let cuLookupTimer = null;

  async function lookupClickUpTaskById(rawInput, { announceNotFound = false } = {}) {
    const token = extractClientTaskIdToken(rawInput);
    if (!token || !cuState.connected) {
      if (announceNotFound) showToast('Ingresa un ID o URL válido de ClickUp');
      return;
    }

    // If already present locally, just highlight it
    const existing = getMergedAllKnownTasks().find(
      (t) =>
        String(t.id || '').toLowerCase() === token.toLowerCase() ||
        String(t.customId || '').toLowerCase() === token.toLowerCase()
    );
    if (existing) {
      cuState.pinnedTasks.set(existing.id, existing);
      const existingGroup = getClickUpTaskRenderGroupKey(existing);
      if (cuState.collapsedGroups.delete(existingGroup)) {
        persistCollapsedClickUpGroups();
      }
      cuState.selectedIdx = 0;
      renderClickUpTasksList();
      return;
    }

    cuState.lookupLoading = true;
    cuState.lastLookupKey = token.toLowerCase();
    if (cuLookupBtn) cuLookupBtn.disabled = true;
    renderClickUpTasksList();

    try {
      const params = new URLSearchParams({ q: rawInput.trim() });
      if (cuState.selectedTeamId) params.set('teamId', cuState.selectedTeamId);
      const res = await fetch(`/api/clickup/task-lookup?${params.toString()}`, { cache: 'no-store' });
      const data = await res.json().catch(() => ({}));
      if (res.ok && data.found && data.task?.id) {
        cuState.pinnedTasks.set(data.task.id, data.task);
        const foundGroup = getClickUpTaskRenderGroupKey(data.task);
        if (cuState.collapsedGroups.delete(foundGroup)) {
          persistCollapsedClickUpGroups();
        }
        cuState.selectedIdx = 0;
        fetchGitHubPrsForTasks([data.task], { refresh: false });
        fetchTaskClaudeSessions([data.task]);
        showToast(`Tarea encontrada: ${data.task.customId || '#' + data.task.id}`);
      } else if (announceNotFound) {
        showToast(`No se encontró la tarea "${token}" en ClickUp`);
      }
    } catch {
      if (announceNotFound) showToast('Error al buscar tarea en ClickUp');
    } finally {
      cuState.lookupLoading = false;
      if (cuLookupBtn) cuLookupBtn.disabled = false;
      renderClickUpTasksList();
    }
  }

  cuSearchInput?.addEventListener('input', () => {
    clearTimeout(cuLookupTimer);
    cuState.selectedIdx = -1;
    syncClickUpSearchClearBtn();
    renderClickUpTasksList();

    const val = (cuSearchInput.value || '').trim();
    if (val && getFilteredClickUpTasks().length === 0 && looksLikeTaskIdOrUrl(val)) {
      const key = extractClientTaskIdToken(val).toLowerCase();
      if (key && key !== cuState.lastLookupKey) {
        cuLookupTimer = setTimeout(() => {
          lookupClickUpTaskById(val, { announceNotFound: false });
        }, 380);
      }
    } else if (!val) {
      cuState.lastLookupKey = '';
    }
  });

  cuSearchClearBtn?.addEventListener('mousedown', (e) => {
    e.preventDefault();
  });

  cuSearchClearBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    clearClickUpSearch({ focusInput: true });
  });

  cuSearchInput?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      clearTimeout(cuLookupTimer);
      const val = (cuSearchInput.value || '').trim();
      const currentFiltered = getFilteredClickUpTasks();
      if (currentFiltered.length === 1 && extractClientTaskIdToken(val)) {
        // Pressing Enter again when the looked-up task is already shown toggles its terminal!
        toggleTaskTerminal(currentFiltered[0]);
      } else if (val) {
        lookupClickUpTaskById(val, { announceNotFound: true });
      }
    }
  });

  cuLookupBtn?.addEventListener('click', () => {
    clearTimeout(cuLookupTimer);
    const val = (cuSearchInput?.value || '').trim();
    if (!val) {
      cuSearchInput?.focus();
      return;
    }
    lookupClickUpTaskById(val, { announceNotFound: true });
  });

  cuLoadMoreBtn?.addEventListener('click', () => {
    loadClickUpTasks({ reset: false });
  });

  cuTaskListEl?.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    const groupHeader = e.target.closest('[data-cu-toggle-group]');
    if (!groupHeader) return;
    e.preventDefault();
    e.stopPropagation();
    const gKey = groupHeader.getAttribute('data-cu-toggle-group');
    toggleClickUpGroupCollapsed(gKey);
  });

  cuTaskListEl?.addEventListener('click', async (e) => {
    const groupHeader = e.target.closest('[data-cu-toggle-group]');
    if (groupHeader) {
      e.preventDefault();
      e.stopPropagation();
      const gKey = groupHeader.getAttribute('data-cu-toggle-group');
      toggleClickUpGroupCollapsed(gKey);
      return;
    }
    const removeTagBtn = e.target.closest('[data-cu-remove-tag]');
    if (removeTagBtn) {
      e.preventDefault();
      e.stopPropagation();
      const tagName = removeTagBtn.getAttribute('data-cu-remove-tag');
      const taskId = removeTagBtn.getAttribute('data-cu-tag-task');
      const task = findClickUpTaskById(taskId);
      if (task && tagName) {
        await removeTagFromClickUpTask(task, tagName);
      }
      return;
    }
    const addTagBtn = e.target.closest('[data-cu-add-tag]');
    if (addTagBtn) {
      e.preventDefault();
      e.stopPropagation();
      const taskId = addTagBtn.getAttribute('data-cu-add-tag');
      if (taskId) {
        await toggleClickUpTagPopover(taskId, addTagBtn);
      }
      return;
    }
    const sessionsBtn = e.target.closest('[data-cu-sessions-btn]');
    if (sessionsBtn) {
      e.preventDefault();
      e.stopPropagation();
      const taskId = sessionsBtn.getAttribute('data-cu-sessions-btn');
      if (taskId) {
        await toggleTaskClaudeSessionsMenu(taskId, sessionsBtn);
      }
      return;
    }
    const closeTaskBtn = e.target.closest('[data-cu-close-task]');
    if (closeTaskBtn) {
      e.stopPropagation();
      const taskId = closeTaskBtn.getAttribute('data-cu-close-task');
      const task = findClickUpTaskById(taskId);
      if (task) launchClaudeCloseTask(task);
      return;
    }
    const killBtn = e.target.closest('[data-cu-kill-term]');
    if (killBtn) {
      e.stopPropagation();
      const taskId = killBtn.getAttribute('data-cu-kill-term');
      const pid = taskId ? taskTerminals.get(taskId) : null;
      if (pid) closeTerminalPane(pid);
      return;
    }
    const copyBtn = e.target.closest('[data-cu-copy-id]');
    if (copyBtn) {
      e.stopPropagation();
      const idText = copyBtn.getAttribute('data-cu-copy-id') || '';
      await navigator.clipboard.writeText(idText);
      showToast(`Copiado: ${idText}`);
      return;
    }
    const openEl = e.target.closest('[data-cu-open-url]');
    if (openEl) {
      e.stopPropagation();
      const url = openEl.getAttribute('data-cu-open-url');
      if (url) openExternalUrl(url);
      return;
    }
    const cardEl = e.target.closest('.mdv-cu-task-item[data-cu-task-id]');
    if (cardEl) {
      const idx = Number(cardEl.getAttribute('data-cu-idx') ?? -1);
      if (idx >= 0) cuState.selectedIdx = idx;
      const taskId = cardEl.getAttribute('data-cu-task-id');
      const task = findClickUpTaskById(taskId);
      if (task) toggleTaskTerminal(task);
    }
  });

  // =========================================================================
  // GOOGLE OAUTH 2.0 + CALENDAR & GMAIL INTERACTIVE CLAUDE CARDS CONTROLLER
  // =========================================================================
  function googleItemHasOpenTerminal(itemKey) {
    if (!itemKey) return false;
    const pid = taskTerminals.get(itemKey);
    return Boolean(pid && termPanes.has(pid));
  }

  function renderGoogleAuthCards() {
    const showAuth = !googleState.connected || googleState.showingSettings;
    if (gcalAuthViewEl) gcalAuthViewEl.hidden = !showAuth;
    if (gcalEventsViewEl) gcalEventsViewEl.hidden = showAuth;
    if (gmailAuthViewEl) gmailAuthViewEl.hidden = !showAuth;
    if (gmailMessagesViewEl) gmailMessagesViewEl.hidden = showAuth;

    const userBadgeText = googleState.email || googleState.name || '';
    if (gcalUserBadgeEl) {
      gcalUserBadgeEl.textContent = userBadgeText;
      gcalUserBadgeEl.hidden = !userBadgeText;
    }
    if (gmailUserBadgeEl) {
      gmailUserBadgeEl.textContent = userBadgeText;
      gmailUserBadgeEl.hidden = !userBadgeText;
    }

    const cards = document.querySelectorAll('[data-google-auth-card]');
    if (!cards.length) return;

    const needsClientJson = !googleState.hasClientCredentials;

    cards.forEach((card) => {
      const tabKind = card.getAttribute('data-google-auth-card') || 'calendar';
      const tabTitle = tabKind === 'mail' ? 'Gmail' : 'Google Calendar';
      const accountHtml = googleState.connected
        ? `
          <div class="mdv-google-account-box">
            <div class="mdv-google-account-meta">
              <strong>${escapeHtmlText(googleState.name || googleState.email || 'Cuenta de Google conectada')}</strong>
              <span>${escapeHtmlText(googleState.email || 'Calendar y Gmail')}</span>
            </div>
            <span class="mdv-cu-term-badge is-open"><span class="mdv-cu-term-dot"></span><span>Conectada</span></span>
          </div>`
        : '';

      const credsDetailsHtml = `
        <div class="mdv-google-adv-creds">
          <div class="mdv-google-adv-body">
            <p class="mdv-google-adv-hint">
              ${
                needsClientJson
                  ? 'Paso 1: carga el JSON de credenciales OAuth de Google (tipo <em>Desktop app</em>, descargado desde Google Cloud Console → APIs y servicios → Credenciales). Paso 2: pulsa <strong>Conectar con Google</strong>.'
                  : '✓ Credenciales OAuth cargadas. Puedes reemplazarlas cargando otro JSON.'
              }
            </p>
            <div class="mdv-cu-actions">
              <label class="mdv-pane-btn" style="cursor:pointer">
                📂 Cargar archivo JSON…
                <input type="file" accept=".json,application/json" data-google-json-file hidden />
              </label>
              <button type="button" class="mdv-pane-btn" data-google-save-json>Guardar credenciales</button>
              ${
                !needsClientJson
                  ? `<button type="button" class="mdv-pane-btn mdv-cu-danger-btn" data-google-clear-json>Quitar credenciales</button>`
                  : ''
              }
            </div>
            <textarea class="mdv-google-json-textarea" data-google-client-json placeholder='o pega aquí el contenido: {"installed":{"client_id":"...apps.googleusercontent.com","client_secret":"GOCSPX-..."}}' spellcheck="false"></textarea>
          </div>
        </div>`;

      card.innerHTML = `
        <div class="mdv-cu-card-head">
          <div>
            <h3>${googleState.connected ? `Cuenta de Google (${tabTitle})` : 'Conectar con Google'}</h3>
            <p>Conecta una sola vez tu cuenta de Google para ver tus eventos de <strong>Calendar</strong> (solo lectura) y tus correos de <strong>Gmail</strong> (leer y marcar como leído; nunca borra ni envía). Haz clic en una tarjeta para ver el detalle y, desde ahí, abrir una terminal con <strong>Claude</strong> sobre ese tema.</p>
          </div>
        </div>

        <div class="mdv-google-scopes-list">
          <span class="mdv-google-scope-pill">📅 calendar.readonly</span>
          <span class="mdv-google-scope-pill">✉ gmail.modify</span>
        </div>

        ${accountHtml}

        ${
          googleState.authError
            ? `<div class="mdv-cu-error">${escapeHtmlText(googleState.authError)}</div>`
            : ''
        }

        ${credsDetailsHtml}

        <div class="mdv-cu-actions">
          <button type="button" class="mdv-cu-primary-btn" data-google-connect-btn>
            ${
              googleState.connecting
                ? 'Esperando autorización… (clic para reintentar) ↗'
                : googleState.connected
                  ? 'Reconectar cuenta de Google ↗'
                  : 'Conectar con Google ↗'
            }
          </button>
          ${
            googleState.connecting
              ? `<button type="button" class="mdv-pane-btn" data-google-cancel-btn>Cancelar</button>`
              : ''
          }
          ${
            googleState.connected
              ? `<button type="button" class="mdv-pane-btn" data-google-back-btn>Volver a ${tabTitle}</button>
                 <button type="button" class="mdv-pane-btn mdv-cu-danger-btn" data-google-disconnect-btn>Desconectar cuenta</button>`
              : ''
          }
        </div>`;
    });
  }

  async function refreshGoogleStatus() {
    try {
      const res = await fetch('/api/google/status', { cache: 'no-store' });
      if (!res.ok) return;
      const st = await res.json();
      googleState.connected = Boolean(st.connected);
      googleState.gmail.canModify = Boolean(st.canModifyMail);
      googleState.hasClientCredentials = Boolean(st.hasClientCredentials);
      googleState.credentialsSource = st.credentialsSource || '';
      googleState.defaultClientJsonPath =
        st.defaultClientJsonPath || googleState.defaultClientJsonPath;
      googleState.email = st.email || '';
      googleState.name = st.name || '';
      renderGoogleAuthCards();
    } catch {}
  }

  let googleConnectTimer = 0;

  function cancelGoogleConnecting() {
    clearTimeout(googleConnectTimer);
    googleConnectTimer = 0;
    googleState.connecting = false;
    renderGoogleAuthCards();
  }

  async function startGoogleOAuthFlow(cardContainer) {
    // Si quedó "esperando" (p.ej. se cerró el navegador), permitir reintentar: se reemplaza el flujo pendiente.
    clearTimeout(googleConnectTimer);
    googleState.authError = '';
    const jsonTextarea = cardContainer?.querySelector('[data-google-client-json]');
    const customClientJson = (jsonTextarea?.value || '').trim();

    googleState.connecting = true;
    renderGoogleAuthCards();
    try {
      const res = await fetch('/api/google/auth/start', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(customClientJson ? { customClientJson } : {})
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok || !data.authUrl) {
        googleState.connecting = false;
        if (data.needsClientJson) {
          googleState.hasClientCredentials = false;
        }
        googleState.authError =
          data.error || 'No se pudo iniciar la autorización OAuth con Google.';
        renderGoogleAuthCards();
        return;
      }
      if (customClientJson) {
        googleState.hasClientCredentials = true;
        googleState.credentialsSource = 'custom';
      }
      await openExternalUrl(data.authUrl);
      googleConnectTimer = setTimeout(() => {
        if (googleState.connecting) {
          googleState.connecting = false;
          googleState.authError = 'No se completó la autorización. Pulsa «Conectar con Google» para reintentar.';
          renderGoogleAuthCards();
        }
      }, 120000);
    } catch {
      googleState.connecting = false;
      googleState.authError = 'Error de red local al preparar inicio OAuth con Google.';
      renderGoogleAuthCards();
    }
  }

  async function disconnectGoogleAccount() {
    googleState.connecting = false;
    googleState.authError = '';
    try {
      await fetch('/api/google/disconnect', { method: 'POST' });
    } catch {}
    googleState.connected = false;
    googleState.showingSettings = false;
    googleState.email = '';
    googleState.name = '';
    googleState.calendar.events = [];
    googleState.gmail.messages = [];
    googleState.gmail.nextPageToken = '';
    if (gcalCountChipEl) gcalCountChipEl.hidden = true;
    if (gmailCountChipEl) gmailCountChipEl.hidden = true;
    renderGoogleAuthCards();
    renderGoogleCalendarList();
    renderGmailMessagesList();
    showToast('Cuenta de Google desconectada');
  }

  document.addEventListener('click', async (e) => {
    const connectBtn = e.target.closest('[data-google-connect-btn]');
    if (connectBtn) {
      e.preventDefault();
      e.stopPropagation();
      const card = connectBtn.closest('[data-google-auth-card]');
      await startGoogleOAuthFlow(card);
      return;
    }
    const cancelBtn = e.target.closest('[data-google-cancel-btn]');
    if (cancelBtn) {
      e.preventDefault();
      e.stopPropagation();
      cancelGoogleConnecting();
      return;
    }
    const backBtn = e.target.closest('[data-google-back-btn]');
    if (backBtn) {
      e.preventDefault();
      e.stopPropagation();
      googleState.showingSettings = false;
      googleState.authError = '';
      renderGoogleAuthCards();
      return;
    }
    const discBtn = e.target.closest('[data-google-disconnect-btn]');
    if (discBtn) {
      e.preventDefault();
      e.stopPropagation();
      await disconnectGoogleAccount();
      return;
    }
    const clearJsonBtn = e.target.closest('[data-google-clear-json]');
    if (clearJsonBtn) {
      e.preventDefault();
      e.stopPropagation();
      await fetch('/api/google/save-client-json', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ customClientJson: '' })
      }).catch(() => {});
      await refreshGoogleStatus();
      showToast('Credenciales OAuth eliminadas');
      return;
    }
    const saveJsonBtn = e.target.closest('[data-google-save-json]');
    if (saveJsonBtn) {
      e.preventDefault();
      e.stopPropagation();
      const card = saveJsonBtn.closest('[data-google-auth-card]');
      const raw = (card?.querySelector('[data-google-client-json]')?.value || '').trim();
      if (!raw) {
        googleState.authError = 'Carga un archivo JSON o pega su contenido primero.';
        renderGoogleAuthCards();
        return;
      }
      try {
        const res = await fetch('/api/google/save-client-json', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ customClientJson: raw })
        });
        const data = await res.json().catch(() => ({}));
        if (!res.ok || !data.ok) {
          googleState.authError = data.error || 'JSON de credenciales inválido.';
        } else {
          googleState.authError = '';
          showToast('Credenciales OAuth guardadas');
        }
      } catch {
        googleState.authError = 'No se pudo guardar el JSON.';
      }
      await refreshGoogleStatus();
      renderGoogleAuthCards();
    }
  });

  document.addEventListener('change', async (e) => {
    const fileInput = e.target.closest?.('[data-google-json-file]');
    if (!fileInput) return;
    const file = fileInput.files?.[0];
    if (!file) return;
    try {
      const text = await file.text();
      const ta = fileInput.closest('[data-google-auth-card]')?.querySelector('[data-google-client-json]');
      if (ta) ta.value = text;
      showToast(`Archivo cargado: ${file.name} — pulsa «Guardar credenciales»`);
    } catch {
      showToast('No se pudo leer el archivo');
    }
    fileInput.value = '';
  });

  function computeCalendarRangeIsoBounds(rangeKey) {
    const now = new Date();
    const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 0, 0, 0, 0);
    if (rangeKey === 'today') {
      const endToday = new Date(now.getFullYear(), now.getMonth(), now.getDate(), 23, 59, 59, 999);
      return { timeMin: startToday.toISOString(), timeMax: endToday.toISOString() };
    }
    if (rangeKey === 'week') {
      const endWeek = new Date(startToday.getTime() + 7 * 86400000);
      return { timeMin: startToday.toISOString(), timeMax: endWeek.toISOString() };
    }
    if (rangeKey === 'recent') {
      const startPast = new Date(startToday.getTime() - 7 * 86400000);
      const endFuture = new Date(startToday.getTime() + 7 * 86400000);
      return { timeMin: startPast.toISOString(), timeMax: endFuture.toISOString() };
    }
    const endUpcoming = new Date(startToday.getTime() + 14 * 86400000);
    return { timeMin: startToday.toISOString(), timeMax: endUpcoming.toISOString() };
  }

  function parseEventStartMs(ev) {
    if (!ev?.startIso) return 0;
    if (ev.isAllDay && /^\d{4}-\d{2}-\d{2}$/.test(ev.startIso)) {
      const [y, m, d] = ev.startIso.split('-').map(Number);
      return new Date(y, m - 1, d, 0, 0, 0, 0).getTime();
    }
    const t = Date.parse(ev.startIso);
    return Number.isNaN(t) ? 0 : t;
  }

  function parseEventEndMs(ev) {
    if (!ev?.endIso) return parseEventStartMs(ev);
    if (ev.isAllDay && /^\d{4}-\d{2}-\d{2}$/.test(ev.endIso)) {
      const [y, m, d] = ev.endIso.split('-').map(Number);
      return new Date(y, m - 1, d, 0, 0, 0, 0).getTime();
    }
    const t = Date.parse(ev.endIso);
    return Number.isNaN(t) ? parseEventStartMs(ev) : t;
  }

  function formatCalendarDayGroupHeader(ev) {
    const ms = parseEventStartMs(ev);
    if (!ms) return 'Eventos';
    const dt = new Date(ms);
    const now = new Date();
    const today0 = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    const target0 = new Date(dt.getFullYear(), dt.getMonth(), dt.getDate()).getTime();
    const diffDays = Math.round((target0 - today0) / 86400000);
    const fullDate = dt.toLocaleDateString('es-ES', {
      weekday: 'short',
      day: 'numeric',
      month: 'short'
    });
    if (diffDays === 0) return `Hoy · ${fullDate}`;
    if (diffDays === 1) return `Mañana · ${fullDate}`;
    if (diffDays === -1) return `Ayer · ${fullDate}`;
    return fullDate.charAt(0).toUpperCase() + fullDate.slice(1);
  }

  function formatCalendarEventTimePill(ev) {
    if (ev.isAllDay) {
      return { text: 'Todo el día', shortCode: '📅 Día', isLiveNow: false };
    }
    const sMs = parseEventStartMs(ev);
    const eMs = parseEventEndMs(ev);
    if (!sMs) {
      return { text: 'Evento', shortCode: '📅 Evento', isLiveNow: false };
    }
    const fmt = (ms) =>
      new Date(ms).toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    const startStr = fmt(sMs);
    const endStr = eMs > sMs ? fmt(eMs) : '';
    const nowMs = Date.now();
    const isLiveNow = nowMs >= sMs && nowMs <= eMs;
    return {
      text: isLiveNow
        ? `● Ahora · ${startStr}${endStr ? '–' + endStr : ''}`
        : `${startStr}${endStr ? ' – ' + endStr : ''}`,
      shortCode: `📅 ${startStr}`,
      isLiveNow
    };
  }

  function getMergedCalendarEvents() {
    const byKey = new Map();
    for (const ev of googleState.calendar.events) {
      if (ev?.itemKey) byKey.set(ev.itemKey, ev);
    }
    for (const [k, ev] of googleState.calendar.pinnedEvents.entries()) {
      if (!byKey.has(k) && googleItemHasOpenTerminal(k)) {
        byKey.set(k, ev);
      }
    }
    return Array.from(byKey.values());
  }

  function findGoogleCalendarEventByKey(itemKey) {
    if (!itemKey) return null;
    return (
      googleState.calendar.events.find((e) => e.itemKey === itemKey) ||
      googleState.calendar.pinnedEvents.get(itemKey) ||
      null
    );
  }

  function getFilteredCalendarEvents() {
    const q = (gcalSearchInput?.value || '').trim().toLowerCase();
    const all = getMergedCalendarEvents();
    const filtered = !q
      ? all
      : all.filter((ev) => {
          if (googleItemHasOpenTerminal(ev.itemKey)) return true;
          const hay = [
            ev.summary || '',
            ev.organizer || '',
            ev.location || '',
            ev.description || '',
            ...(Array.isArray(ev.attendees)
              ? ev.attendees.map((a) => `${a.name || ''} ${a.email || ''}`)
              : [])
          ]
            .join(' ')
            .toLowerCase();
          return hay.includes(q);
        });

    return [...filtered].sort((a, b) => {
      const openA = googleItemHasOpenTerminal(a.itemKey);
      const openB = googleItemHasOpenTerminal(b.itemKey);
      if (openA !== openB) return openA ? -1 : 1;
      return parseEventStartMs(a) - parseEventStartMs(b);
    });
  }

  function renderGoogleCalendarList() {
    if (gcalSearchClearBtn) {
      gcalSearchClearBtn.hidden = !(gcalSearchInput && gcalSearchInput.value.length > 0);
    }
    if (!gcalListEl) return;
    const allEvents = googleState.calendar.events;
    const filtered = getFilteredCalendarEvents();

    if (gcalCountChipEl) {
      gcalCountChipEl.textContent = String(allEvents.length);
      gcalCountChipEl.hidden = !googleState.connected;
    }
    if (gcalEmptyEl) {
      gcalEmptyEl.hidden = googleState.calendar.loading || filtered.length > 0;
    }
    if (googleState.calendar.selectedIdx >= filtered.length) {
      googleState.calendar.selectedIdx = filtered.length - 1;
    }

    const OPEN_KEY = '__open_terms__';
    const getGroupKey = (ev) =>
      googleItemHasOpenTerminal(ev.itemKey) ? OPEN_KEY : formatCalendarDayGroupHeader(ev);
    const counts = new Map();
    for (const ev of filtered) {
      const gk = getGroupKey(ev);
      counts.set(gk, (counts.get(gk) || 0) + 1);
    }

    let lastGroup = null;
    const focusedTaskId = getActiveTerminalTaskId();
    const zoneIsTerm = focusZone === 'terminal';
    const htmlParts = [];

    filtered.forEach((ev, idx) => {
      const gk = getGroupKey(ev);
      if (gk !== lastGroup) {
        lastGroup = gk;
        if (gk === OPEN_KEY) {
          htmlParts.push(`
            <li class="mdv-cu-status-group is-open-terms-group" aria-hidden="true">
              <span class="mdv-cu-term-group-glyph">&gt;_</span>
              <span class="mdv-cu-status-group-name">Terminales abiertas</span>
              <span class="mdv-cu-status-group-count">${counts.get(gk) || 0}</span>
            </li>`);
        } else {
          htmlParts.push(`
            <li class="mdv-cu-status-group" aria-hidden="true">
              <span class="mdv-cu-status-dot" style="background:#3b82f6"></span>
              <span class="mdv-cu-status-group-name">${escapeHtmlText(gk)}</span>
              <span class="mdv-cu-status-group-count">${counts.get(gk) || 0}</span>
            </li>`);
        }
      }

      const timeSpec = formatCalendarEventTimePill(ev);
      const paneId = taskTerminals.get(ev.itemKey);
      const termPane = paneId ? termPanes.get(paneId) : null;
      const hasTerm = Boolean(termPane);
      const spec = getTaskTermVisualSpec(termPane);
      const termCardCls = spec.cardCls ? ` ${spec.cardCls}` : '';
      let termBadgeHtml = `<span class="mdv-cu-term-badge ${spec.badgeCls}" title="Haz clic para abrir terminal con Claude sobre este evento">${escapeHtmlText(spec.label)}</span>`;
      if (hasTerm) {
        termBadgeHtml = `
          <span class="mdv-cu-term-badge ${spec.badgeCls}" title="${escapeHtmlText(spec.title)}">
            <span class="mdv-cu-term-dot"></span>
            <span>${escapeHtmlText(spec.label)}</span>
          </span>
          <button type="button" class="mdv-cu-term-kill" data-gcal-kill-term="${escapeHtmlText(ev.itemKey)}" title="Cerrar y terminar proceso del terminal">✕</button>`;
      }

      const isSel = idx === googleState.calendar.selectedIdx;
      const isTermFocused = Boolean(focusedTaskId && ev.itemKey === focusedTaskId);
      const focusCardCls = isTermFocused
        ? ` is-term-focused${zoneIsTerm ? ' is-term-zone-live' : ''}`
        : '';

      const attCount = Array.isArray(ev.attendees) ? ev.attendees.length : 0;
      const respLabel =
        ev.selfResponseStatus === 'accepted'
          ? '✓ Asistiré'
          : ev.selfResponseStatus === 'tentative'
            ? '~ Quizás'
            : ev.selfResponseStatus === 'needsAction'
              ? '? Pendiente'
              : '';
      const descSnippet = String(ev.description || '')
        .replace(/\s+/g, ' ')
        .trim()
        .slice(0, 180);

      htmlParts.push(`
        <li class="mdv-cu-task-item mdv-gcal-item${isSel ? ' is-selected' : ''}${termCardCls}${focusCardCls}" data-gcal-idx="${idx}" data-gcal-item-key="${escapeHtmlText(ev.itemKey)}" data-cu-has-term="${hasTerm ? '1' : '0'}" data-gcal-url="${escapeHtmlText(ev.htmlLink || '')}">
          <div class="mdv-cu-task-top">
            <span class="mdv-gcal-time-pill${timeSpec.isLiveNow ? ' is-live-now' : ''}">${escapeHtmlText(timeSpec.text)}</span>
            <span class="mdv-cu-focus-pill" data-cu-focus-pill${isTermFocused ? '' : ' hidden'} title="El terminal de este evento está en foco">◉ En foco</span>
            <div class="mdv-cu-term-wrap">
              ${
                ev.meetUrl
                  ? `<button type="button" class="mdv-gcal-meet-btn" data-gcal-open-url="${escapeHtmlText(ev.meetUrl)}" title="Unirse a videollamada (${escapeHtmlText(ev.meetUrl)})">🎥 Meet</button>`
                  : ''
              }
              ${termBadgeHtml}
              <button type="button" class="mdv-pane-btn mdv-cu-open-btn" data-gcal-open-url="${escapeHtmlText(ev.htmlLink || 'https://calendar.google.com')}" title="Abrir evento en Google Calendar">↗</button>
            </div>
          </div>
          <div class="mdv-cu-task-title">${escapeHtmlText(ev.summary)}</div>
          ${descSnippet ? `<div class="mdv-gitem-snippet">${escapeHtmlText(descSnippet)}</div>` : ''}
          <div class="mdv-cu-task-meta">
            ${respLabel ? `<span>${escapeHtmlText(respLabel)}</span>` : ''}
            ${ev.organizer ? `<span>Org: ${escapeHtmlText(ev.organizer)}</span>` : ''}
            ${attCount > 0 ? `<span>👥 ${attCount} ${attCount === 1 ? 'asistente' : 'asistentes'}</span>` : ''}
            ${ev.location ? `<span class="mdv-cu-list-crumb" title="${escapeHtmlText(ev.location)}">📍 ${escapeHtmlText(ev.location)}</span>` : ''}
          </div>
        </li>`);
    });

    gcalListEl.innerHTML = htmlParts.join('');
  }

  async function loadGoogleCalendarEvents({ silent = false } = {}) {
    if (googleState.calendar.loading) return;
    if (!googleState.connected) {
      renderGoogleAuthCards();
      return;
    }
    googleState.calendar.loading = true;
    if (!silent && gcalErrorEl) gcalErrorEl.hidden = true;
    if (!silent) {
      if (gcalLoadingEl) gcalLoadingEl.hidden = false;
      if (gcalEmptyEl) gcalEmptyEl.hidden = true;
    }

    try {
      const range = googleState.calendar.range || 'upcoming';
      const bounds = computeCalendarRangeIsoBounds(range);
      const params = new URLSearchParams({
        range,
        timeMin: bounds.timeMin,
        timeMax: bounds.timeMax
      });
      const res = await fetch(`/api/google/calendar/events?${params.toString()}`, {
        cache: 'no-store'
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) {
        if (data.unauthorized || res.status === 401) {
          googleState.connected = false;
          googleState.showingSettings = false;
          googleState.authError = data.error || 'Sesión de Google expirada.';
          renderGoogleAuthCards();
          return;
        }
        if (!silent && gcalErrorEl) {
          gcalErrorEl.textContent = data.error || 'No se pudieron obtener los eventos.';
          gcalErrorEl.hidden = false;
        }
        return;
      }
      if (data.email) googleState.email = data.email;
      if (data.name) googleState.name = data.name;
      googleState.calendar.events = Array.isArray(data.events) ? data.events : [];
      for (const ev of googleState.calendar.events) {
        if (ev?.itemKey && googleState.calendar.pinnedEvents.has(ev.itemKey)) {
          googleState.calendar.pinnedEvents.set(ev.itemKey, ev);
        }
      }
    } catch {
      if (!silent && gcalErrorEl) {
        gcalErrorEl.textContent = 'Error de conexión al consultar Google Calendar.';
        gcalErrorEl.hidden = false;
      }
    } finally {
      googleState.calendar.loading = false;
      if (gcalLoadingEl) gcalLoadingEl.hidden = true;
      renderGoogleAuthCards();
      renderGoogleCalendarList();
    }
  }

  async function ensureGoogleCalendarBootstrapped() {
    renderGoogleAuthCards();
    if (googleState.calendar.loadedOnce) return;
    googleState.calendar.loadedOnce = true;
    await refreshGoogleStatus();
    requestPtyPrewarm(resolveTaskTerminalSpawnSpec());
    if (googleState.connected) {
      await loadGoogleCalendarEvents({ silent: false });
    }
  }

  async function toggleGoogleCalendarTerminal(ev) {
    if (!ev?.itemKey) return;
    const existingPaneId = taskTerminals.get(ev.itemKey);
    const existingPane = existingPaneId ? termPanes.get(existingPaneId) : null;

    if (!existingPane) {
      if (existingPaneId) taskTerminals.delete(ev.itemKey);
      const timeSpec = formatCalendarEventTimePill(ev);
      const spec = resolveTaskTerminalSpawnSpec();
      const newPane = createTerminalPane({
        cwd: spec.cwd,
        wslDistro: spec.wslDistro,
        taskMeta: {
          id: ev.itemKey,
          code: timeSpec.shortCode,
          name: ev.summary || 'Evento Calendar',
          url: ev.htmlLink || 'https://calendar.google.com',
          status: timeSpec.text,
          statusColor: '#3b82f6'
        }
      });
      taskTerminals.set(ev.itemKey, newPane.id);
      googleState.calendar.pinnedEvents.set(ev.itemKey, ev);
      mountAndBootTaskPane(newPane, '');
      syncTaskCardAfterTermChange(ev.itemKey);
      scheduleSaveWorkspaceState();
      showToast(`Claude · Evento: ${ev.summary}`);

      try {
        const prepRes = await fetch('/api/google/prepare-context', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            kind: 'calendar',
            event: ev,
            wslDistro: newPane.wslDistro || '',
            isInstabox: Boolean(newPane.instabox)
          })
        });
        const prepData = await prepRes.json().catch(() => ({}));
        if (prepRes.ok && prepData?.shellCommand) {
          newPane.runShellCommand(prepData.shellCommand);
        } else {
          newPane.runShellCommand('claude');
        }
      } catch {
        newPane.runShellCommand('claude');
      }
      return;
    }

    if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      if (existingPane.isHidden) {
        showTerminalPane(existingPane.id);
      } else {
        clearZoomedTerminalPane({ fit: false });
        existingPane.ensureHealthyConnection?.({ afterWake: false });
        setFocusZone('terminal', existingPane.id, false);
        requestAnimationFrame(() => {
          fitAllTerminals(false, { repaint: true });
        });
      }
      return;
    }

    if (existingPane.isHidden) {
      showTerminalPane(existingPane.id);
    } else if (zoomedTermPaneId && zoomedTermPaneId !== existingPane.id) {
      clearZoomedTerminalPane({ fit: false });
      existingPane.ensureHealthyConnection?.({ afterWake: false });
      setFocusZone('terminal', existingPane.id, false);
      requestAnimationFrame(() => {
        fitAllTerminals(false, { repaint: true });
      });
    } else {
      hideTerminalPane(existingPane.id);
    }
  }

  function moveGoogleCalendarSelection(delta) {
    if (!gcalListEl) return;
    const items = Array.from(gcalListEl.querySelectorAll('.mdv-gcal-item'));
    if (!items.length) return;
    if (googleState.calendar.selectedIdx < 0) {
      googleState.calendar.selectedIdx = 0;
    } else {
      googleState.calendar.selectedIdx = Math.min(
        items.length - 1,
        Math.max(0, googleState.calendar.selectedIdx + delta)
      );
    }
    items.forEach((li, i) => li.classList.toggle('is-selected', i === googleState.calendar.selectedIdx));
    items[googleState.calendar.selectedIdx]?.scrollIntoView({ block: 'nearest' });
  }

  function toggleSelectedGoogleCalendarTerminal() {
    let sel = gcalListEl?.querySelector('.mdv-gcal-item.is-selected');
    if (!sel) {
      moveGoogleCalendarSelection(0);
      sel = gcalListEl?.querySelector('.mdv-gcal-item.is-selected');
    }
    const key = sel?.getAttribute('data-gcal-item-key');
    const ev = findGoogleCalendarEventByKey(key);
    if (ev) toggleGoogleCalendarTerminal(ev);
  }

  function openSelectedGoogleCalendarEvent() {
    let sel = gcalListEl?.querySelector('.mdv-gcal-item.is-selected');
    if (!sel) {
      moveGoogleCalendarSelection(0);
      sel = gcalListEl?.querySelector('.mdv-gcal-item.is-selected');
    }
    const url = sel?.getAttribute('data-gcal-url');
    if (url) openExternalUrl(url);
  }

  // ---- Diálogo de detalle de evento (calendario mensual + detalles + "Abrir con Claude") ----
  const CAL_WEEKDAYS = ['L', 'M', 'X', 'J', 'V', 'S', 'D'];

  function calDayKey(d) {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const dd = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${dd}`;
  }

  // Días (clave YYYY-MM-DD) que cubre un evento. En eventos de día completo `end` es exclusivo.
  function calEventDayKeys(ev) {
    const sMs = parseEventStartMs(ev);
    if (!sMs) return [];
    let eMs = parseEventEndMs(ev);
    const start = new Date(sMs);
    start.setHours(0, 0, 0, 0);
    const lastMs = ev.isAllDay ? eMs - 1 : eMs;
    const keys = [];
    const cur = new Date(start);
    let guard = 0;
    do {
      keys.push(calDayKey(cur));
      cur.setDate(cur.getDate() + 1);
      guard++;
    } while (cur.getTime() <= Math.max(lastMs, sMs) && guard < 60);
    return keys;
  }

  function formatCalendarFullWhen(ev) {
    const sMs = parseEventStartMs(ev);
    if (!sMs) return '';
    const eMs = parseEventEndMs(ev);
    const dayFmt = { weekday: 'long', day: 'numeric', month: 'long' };
    const cap = (t) => t.charAt(0).toUpperCase() + t.slice(1);
    const dayStr = (ms) => cap(new Date(ms).toLocaleDateString('es-ES', dayFmt));
    const timeStr = (ms) => new Date(ms).toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    if (ev.isAllDay) {
      const lastDay = eMs - 1 > sMs ? eMs - 1 : sMs;
      const same = calDayKey(new Date(sMs)) === calDayKey(new Date(lastDay));
      return same ? `${dayStr(sMs)} · Todo el día` : `${dayStr(sMs)} → ${dayStr(lastDay)} · Todo el día`;
    }
    if (eMs <= sMs) return `${dayStr(sMs)} · ${timeStr(sMs)}`;
    const sameDay = calDayKey(new Date(sMs)) === calDayKey(new Date(eMs));
    return sameDay
      ? `${dayStr(sMs)} · ${timeStr(sMs)} – ${timeStr(eMs)}`
      : `${dayStr(sMs)} ${timeStr(sMs)} → ${dayStr(eMs)} ${timeStr(eMs)}`;
  }

  // La descripción de Google puede traer HTML: se pasa a texto y se enlazan las URLs.
  function calDescriptionToHtml(raw) {
    const tmp = document.createElement('div');
    tmp.innerHTML = String(raw || '').replace(/<br\s*\/?>/gi, '\n').replace(/<\/(p|div|li)>/gi, '\n');
    const text = (tmp.textContent || '').replace(/\n{3,}/g, '\n\n').trim();
    return escapeHtmlText(text).replace(
      /(https?:\/\/[^\s<>"']+)/g,
      (u) => `<a href="#" data-cal-link="${u}">${u}</a>`
    );
  }

  function openCalendarEventDialog(ev) {
    if (!ev || !modalEl || !modalBodyEl) return;
    const startMs = parseEventStartMs(ev) || Date.now();
    const startDate = new Date(startMs);
    const dlg = {
      ev,
      viewYear: startDate.getFullYear(),
      viewMonth: startDate.getMonth(),
      selectedDay: calDayKey(startDate),
      closed: false
    };
    const eventsByDay = () => {
      const map = new Map();
      for (const e of getMergedCalendarEvents()) {
        for (const k of calEventDayKeys(e)) {
          if (!map.has(k)) map.set(k, []);
          map.get(k).push(e);
        }
      }
      for (const list of map.values()) list.sort((a, b) => parseEventStartMs(a) - parseEventStartMs(b));
      return map;
    };

    const render = () => {
      if (dlg.closed) return;
      const byDay = eventsByDay();
      const cur = dlg.ev;
      const curDays = new Set(calEventDayKeys(cur));
      const todayKey = calDayKey(new Date());
      const first = new Date(dlg.viewYear, dlg.viewMonth, 1);
      const monthLabel = first.toLocaleDateString('es-ES', { month: 'long', year: 'numeric' });
      const offset = (first.getDay() + 6) % 7; // semana empieza en lunes
      const cells = [];
      for (let i = 0; i < 42; i++) {
        const d = new Date(dlg.viewYear, dlg.viewMonth, 1 - offset + i);
        const key = calDayKey(d);
        const inMonth = d.getMonth() === dlg.viewMonth;
        const n = (byDay.get(key) || []).length;
        const cls = [
          'mdv-cal-day',
          inMonth ? '' : 'is-other',
          key === todayKey ? 'is-today' : '',
          curDays.has(key) ? 'is-event-day' : '',
          key === dlg.selectedDay ? 'is-selected' : '',
          n ? 'has-events' : ''
        ]
          .filter(Boolean)
          .join(' ');
        cells.push(
          `<button type="button" class="${cls}" data-cal-day="${key}" title="${n ? `${n} ${n === 1 ? 'evento' : 'eventos'}` : 'Sin eventos cargados'}"><span>${d.getDate()}</span>${n ? '<i class="mdv-cal-dot"></i>' : ''}</button>`
        );
      }

      const dayEvents = byDay.get(dlg.selectedDay) || [];
      const chips = dayEvents.length
        ? dayEvents
            .map((e) => {
              const t = formatCalendarEventTimePill(e);
              const active = e.itemKey === cur.itemKey;
              return `<button type="button" class="mdv-cal-chip${active ? ' is-active' : ''}" data-cal-pick="${escapeHtmlText(e.itemKey)}"><span class="mdv-cal-chip-time">${escapeHtmlText(t.text.replace(/^● Ahora · /, ''))}</span><span class="mdv-cal-chip-title">${escapeHtmlText(e.summary || '(Sin título)')}</span></button>`;
            })
            .join('')
        : '<div class="mdv-mail-note">No hay eventos cargados para este día (solo se cargan los próximos).</div>';

      const att = Array.isArray(cur.attendees) ? cur.attendees : [];
      const respIcon = (st) =>
        st === 'accepted' ? '✓' : st === 'declined' ? '✕' : st === 'tentative' ? '~' : '?';
      const attHtml = att.length
        ? `<div class="mdv-cal-row"><span class="mdv-cal-label">Asistentes (${att.length})</span><div class="mdv-cal-atts">${att
            .slice(0, 30)
            .map(
              (a) =>
                `<span class="mdv-cal-att is-${escapeHtmlText(a.responseStatus || 'needsAction')}${a.isSelf ? ' is-self' : ''}" title="${escapeHtmlText(a.email || '')}"><b>${respIcon(a.responseStatus)}</b> ${escapeHtmlText(a.name || a.email || '')}${a.isOrganizer ? ' <em>(organizador)</em>' : ''}${a.isSelf ? ' <em>(tú)</em>' : ''}</span>`
            )
            .join('')}${att.length > 30 ? `<span class="mdv-cal-att">… y ${att.length - 30} más</span>` : ''}</div></div>`
        : '';
      const respLabel =
        cur.selfResponseStatus === 'accepted'
          ? '✓ Asistiré'
          : cur.selfResponseStatus === 'tentative'
            ? '~ Quizás'
            : cur.selfResponseStatus === 'declined'
              ? '✕ Rechazado'
              : cur.selfResponseStatus === 'needsAction'
                ? '? Pendiente de responder'
                : '';
      const desc = calDescriptionToHtml(cur.description);

      const wrap = document.createElement('div');
      wrap.className = 'mdv-cal-dialog';
      wrap.innerHTML = `
        <div class="mdv-mail-head">
          <h3 class="mdv-mail-subject">${escapeHtmlText(cur.summary || '(Sin título)')}</h3>
          <button type="button" class="mdv-notify-close" data-cal-close title="Cerrar (Esc)">✕</button>
        </div>
        <div class="mdv-cal-body">
        <div class="mdv-cal-month">
          <div class="mdv-cal-month-head">
            <button type="button" class="mdv-pane-btn" data-cal-nav="-1" aria-label="Mes anterior">‹</button>
            <strong class="mdv-cal-month-label">${escapeHtmlText(monthLabel.charAt(0).toUpperCase() + monthLabel.slice(1))}</strong>
            <button type="button" class="mdv-pane-btn" data-cal-nav="1" aria-label="Mes siguiente">›</button>
            <button type="button" class="mdv-pane-btn" data-cal-nav="today" style="margin-left:auto">Hoy</button>
          </div>
          <div class="mdv-cal-grid mdv-cal-weekdays">${CAL_WEEKDAYS.map((w) => `<span>${w}</span>`).join('')}</div>
          <div class="mdv-cal-grid">${cells.join('')}</div>
        </div>
        <div class="mdv-cal-chips">${chips}</div>
        <div class="mdv-cal-details">
          <div class="mdv-cal-row"><span class="mdv-cal-label">Cuándo</span><span>${escapeHtmlText(formatCalendarFullWhen(cur))}</span></div>
          ${cur.location ? `<div class="mdv-cal-row"><span class="mdv-cal-label">Lugar</span><span>${escapeHtmlText(cur.location)}</span></div>` : ''}
          ${cur.organizer ? `<div class="mdv-cal-row"><span class="mdv-cal-label">Organiza</span><span>${escapeHtmlText(cur.organizer)}</span></div>` : ''}
          ${respLabel ? `<div class="mdv-cal-row"><span class="mdv-cal-label">Tu respuesta</span><span>${escapeHtmlText(respLabel)}</span></div>` : ''}
          ${cur.meetUrl ? `<div class="mdv-cal-row"><span class="mdv-cal-label">Videollamada</span><span><a href="#" data-cal-link="${escapeHtmlText(cur.meetUrl)}">${escapeHtmlText(cur.meetUrl)}</a></span></div>` : ''}
          ${attHtml}
          ${desc ? `<div class="mdv-cal-row is-desc"><span class="mdv-cal-label">Descripción</span><div class="mdv-cal-desc">${desc}</div></div>` : ''}
        </div>
        </div>
        <div class="mdv-mail-foot">
          <button type="button" class="mdv-cu-primary-btn" data-cal-claude>✦ Abrir con Claude</button>
          ${cur.meetUrl ? '<button type="button" class="mdv-pane-btn" data-cal-meet>🎥 Unirse a Meet</button>' : ''}
          <button type="button" class="mdv-pane-btn" data-cal-gcal>Ver en Google Calendar ↗</button>
          <button type="button" class="mdv-pane-btn" data-cal-close style="margin-left:auto">Cerrar</button>
        </div>`;
      modalBodyEl.replaceChildren(wrap);

      wrap.addEventListener('click', (e) => {
        if (e.target.closest('[data-cal-close]')) {
          closeDialog();
          return;
        }
        const nav = e.target.closest('[data-cal-nav]')?.getAttribute('data-cal-nav');
        if (nav) {
          if (nav === 'today') {
            const t = new Date();
            dlg.viewYear = t.getFullYear();
            dlg.viewMonth = t.getMonth();
            dlg.selectedDay = calDayKey(t);
          } else {
            const d = new Date(dlg.viewYear, dlg.viewMonth + Number(nav), 1);
            dlg.viewYear = d.getFullYear();
            dlg.viewMonth = d.getMonth();
          }
          render();
          return;
        }
        const day = e.target.closest('[data-cal-day]')?.getAttribute('data-cal-day');
        if (day) {
          dlg.selectedDay = day;
          const list = eventsByDay().get(day) || [];
          // Si el día tiene eventos y el actual no es de ese día, se muestra el primero
          if (list.length && !list.some((x) => x.itemKey === dlg.ev.itemKey)) dlg.ev = list[0];
          render();
          return;
        }
        const pick = e.target.closest('[data-cal-pick]')?.getAttribute('data-cal-pick');
        if (pick) {
          const next = findGoogleCalendarEventByKey(pick);
          if (next) dlg.ev = next;
          render();
          return;
        }
        const link = e.target.closest('[data-cal-link]');
        if (link) {
          e.preventDefault();
          const url = link.getAttribute('data-cal-link');
          if (/^https?:\/\//i.test(url)) openBrowserPicker(url);
          return;
        }
        if (e.target.closest('[data-cal-claude]')) {
          // Comportamiento anterior al clic en el evento: abrir/ocultar su terminal con Claude
          const target = dlg.ev;
          closeDialog();
          toggleGoogleCalendarTerminal(target);
          return;
        }
        if (e.target.closest('[data-cal-meet]')) {
          if (dlg.ev.meetUrl) openBrowserPicker(dlg.ev.meetUrl);
          return;
        }
        if (e.target.closest('[data-cal-gcal]')) {
          openExternalUrl(dlg.ev.htmlLink || 'https://calendar.google.com');
        }
      });
    };

    const closeDialog = () => {
      dlg.closed = true;
      modalEl.hidden = true;
      modalBodyEl.replaceChildren();
      if (focusZone === 'terminal') activeTermPane()?.term?.focus?.();
    };

    if (document.activeElement?.closest?.('.xterm')) document.activeElement.blur();
    render();
    modalEl.hidden = false;
  }

  function openSelectedGoogleCalendarDialog() {
    let sel = gcalListEl?.querySelector('.mdv-gcal-item.is-selected');
    if (!sel) {
      moveGoogleCalendarSelection(0);
      sel = gcalListEl?.querySelector('.mdv-gcal-item.is-selected');
    }
    const ev = findGoogleCalendarEventByKey(sel?.getAttribute('data-gcal-item-key'));
    if (ev) openCalendarEventDialog(ev);
  }

  // ---- Gmail Controller ----
  function formatGmailShortDate(ms) {
    const num = Number(ms || 0);
    if (!num) return '';
    const dt = new Date(num);
    if (Number.isNaN(dt.getTime())) return '';
    const now = new Date();
    const sameDay =
      dt.getFullYear() === now.getFullYear() &&
      dt.getMonth() === now.getMonth() &&
      dt.getDate() === now.getDate();
    if (sameDay) {
      return dt.toLocaleTimeString('es-ES', { hour: '2-digit', minute: '2-digit' });
    }
    const sameYear = dt.getFullYear() === now.getFullYear();
    return dt.toLocaleDateString(
      'es-ES',
      sameYear ? { day: 'numeric', month: 'short' } : { day: 'numeric', month: 'short', year: '2-digit' }
    );
  }

  function getMergedGmailMessages() {
    const byKey = new Map();
    for (const m of googleState.gmail.messages) {
      if (m?.itemKey) byKey.set(m.itemKey, m);
    }
    for (const [k, m] of googleState.gmail.pinnedMessages.entries()) {
      if (!byKey.has(k) && googleItemHasOpenTerminal(k)) {
        byKey.set(k, m);
      }
    }
    return Array.from(byKey.values());
  }

  function findGmailMessageByKey(itemKey) {
    if (!itemKey) return null;
    return (
      googleState.gmail.messages.find((m) => m.itemKey === itemKey) ||
      googleState.gmail.pinnedMessages.get(itemKey) ||
      null
    );
  }

  function getFilteredGmailMessages() {
    const q = (gmailSearchInput?.value || '').trim().toLowerCase();
    const serverQ = (googleState.gmail.serverQuery || '').trim().toLowerCase();
    const all = getMergedGmailMessages();
    const filtered =
      !q || q === serverQ
        ? all
        : all.filter((m) => {
            if (googleItemHasOpenTerminal(m.itemKey)) return true;
            const hay = [
              m.subject || '',
              m.from || '',
              m.fromName || '',
              m.fromEmail || '',
              m.snippet || '',
              ...(Array.isArray(m.attachments) ? m.attachments.map((a) => a.filename) : [])
            ]
              .join(' ')
              .toLowerCase();
            return hay.includes(q);
          });

    return [...filtered].sort((a, b) => {
      const openA = googleItemHasOpenTerminal(a.itemKey);
      const openB = googleItemHasOpenTerminal(b.itemKey);
      if (openA !== openB) return openA ? -1 : 1;
      return Number(b.internalDateMs || 0) - Number(a.internalDateMs || 0);
    });
  }

  function renderGmailMessagesList() {
    if (gmailSearchClearBtn) {
      gmailSearchClearBtn.hidden = !(gmailSearchInput && gmailSearchInput.value.length > 0);
    }
    if (!gmailListEl) return;
    const allMsgs = googleState.gmail.messages;
    const filtered = getFilteredGmailMessages();

    if (gmailCountChipEl) {
      const unreadCount = allMsgs.filter((m) => m.isUnread).length;
      gmailCountChipEl.textContent = String(unreadCount > 0 ? unreadCount : allMsgs.length);
      gmailCountChipEl.hidden = !googleState.connected;
    }
    if (gmailEmptyEl) {
      gmailEmptyEl.hidden = googleState.gmail.loading || filtered.length > 0;
    }
    if (gmailMoreWrapEl) {
      gmailMoreWrapEl.hidden = !googleState.gmail.nextPageToken;
    }
    if (googleState.gmail.selectedIdx >= filtered.length) {
      googleState.gmail.selectedIdx = filtered.length - 1;
    }

    const OPEN_KEY = '__open_terms__';
    const LIST_KEY = '__mails__';
    const counts = new Map();
    for (const m of filtered) {
      const gk = googleItemHasOpenTerminal(m.itemKey) ? OPEN_KEY : LIST_KEY;
      counts.set(gk, (counts.get(gk) || 0) + 1);
    }

    let lastGroup = null;
    const focusedTaskId = getActiveTerminalTaskId();
    const zoneIsTerm = focusZone === 'terminal';
    const htmlParts = [];

    const filterLabelMap = {
      inbox: 'Recibidos',
      unread: 'No leídos',
      important: 'Importantes',
      starred: 'Destacados',
      all: 'Todos los correos'
    };
    const activeBoxLabel = googleState.gmail.serverQuery
      ? `Búsqueda: ${googleState.gmail.serverQuery}`
      : filterLabelMap[googleState.gmail.filter] || 'Correos';

    filtered.forEach((m, idx) => {
      const hasOpen = googleItemHasOpenTerminal(m.itemKey);
      const gk = hasOpen ? OPEN_KEY : LIST_KEY;
      if (gk !== lastGroup) {
        lastGroup = gk;
        if (gk === OPEN_KEY) {
          htmlParts.push(`
            <li class="mdv-cu-status-group is-open-terms-group" aria-hidden="true">
              <span class="mdv-cu-term-group-glyph">&gt;_</span>
              <span class="mdv-cu-status-group-name">Terminales abiertas</span>
              <span class="mdv-cu-status-group-count">${counts.get(gk) || 0}</span>
            </li>`);
        } else {
          htmlParts.push(`
            <li class="mdv-cu-status-group" aria-hidden="true">
              <span class="mdv-cu-status-dot" style="background:#ea4335"></span>
              <span class="mdv-cu-status-group-name">${escapeHtmlText(activeBoxLabel)}</span>
              <span class="mdv-cu-status-group-count">${counts.get(gk) || 0}</span>
            </li>`);
        }
      }

      const paneId = taskTerminals.get(m.itemKey);
      const termPane = paneId ? termPanes.get(paneId) : null;
      const hasTerm = Boolean(termPane);
      const spec = getTaskTermVisualSpec(termPane);
      const termCardCls = spec.cardCls ? ` ${spec.cardCls}` : '';
      let termBadgeHtml = `<span class="mdv-cu-term-badge ${spec.badgeCls}" title="Haz clic para abrir terminal con Claude sobre este correo">${escapeHtmlText(spec.label)}</span>`;
      if (hasTerm) {
        termBadgeHtml = `
          <span class="mdv-cu-term-badge ${spec.badgeCls}" title="${escapeHtmlText(spec.title)}">
            <span class="mdv-cu-term-dot"></span>
            <span>${escapeHtmlText(spec.label)}</span>
          </span>
          <button type="button" class="mdv-cu-term-kill" data-gmail-kill-term="${escapeHtmlText(m.itemKey)}" title="Cerrar y terminar proceso del terminal">✕</button>`;
      }

      const isSel = idx === googleState.gmail.selectedIdx;
      const isTermFocused = Boolean(focusedTaskId && m.itemKey === focusedTaskId);
      const focusCardCls = isTermFocused
        ? ` is-term-focused${zoneIsTerm ? ' is-term-zone-live' : ''}`
        : '';
      const unreadCls = m.isUnread ? ' is-unread' : '';
      const senderLabel = m.fromName || m.fromEmail || m.from || 'Remitente';
      const dateStr = formatGmailShortDate(m.internalDateMs);
      const attCount = Array.isArray(m.attachments) ? m.attachments.length : 0;

      htmlParts.push(`
        <li class="mdv-cu-task-item mdv-gmail-item${unreadCls}${isSel ? ' is-selected' : ''}${termCardCls}${focusCardCls}" data-gmail-idx="${idx}" data-gmail-item-key="${escapeHtmlText(m.itemKey)}" data-cu-has-term="${hasTerm ? '1' : '0'}" data-gmail-url="${escapeHtmlText(m.webUrl || '')}">
          <div class="mdv-cu-task-top">
            <span class="mdv-gmail-sender-pill" title="${escapeHtmlText(m.from || senderLabel)}">
              ${m.isUnread ? '<span class="mdv-gmail-unread-dot" title="No leído"></span>' : ''}
              ${m.isStarred ? '<span class="mdv-gmail-star" title="Destacado">★</span>' : ''}
              <span>${escapeHtmlText(senderLabel)}</span>
            </span>
            <span class="mdv-cu-focus-pill" data-cu-focus-pill${isTermFocused ? '' : ' hidden'} title="El terminal de este correo está en foco">◉ En foco</span>
            <div class="mdv-cu-term-wrap">
              ${termBadgeHtml}
              <button type="button" class="mdv-pane-btn mdv-cu-open-btn" data-gmail-open-url="${escapeHtmlText(m.webUrl || 'https://mail.google.com')}" title="Abrir hilo en Gmail">↗</button>
            </div>
          </div>
          <div class="mdv-cu-task-title">${escapeHtmlText(m.subject)}</div>
          ${m.snippet ? `<div class="mdv-gitem-snippet">${escapeHtmlText(m.snippet)}</div>` : ''}
          <div class="mdv-cu-task-meta">
            ${dateStr ? `<span>${escapeHtmlText(dateStr)}</span>` : ''}
            ${m.fromEmail && m.fromEmail !== senderLabel ? `<span class="mdv-cu-list-crumb">${escapeHtmlText(m.fromEmail)}</span>` : ''}
            ${attCount > 0 ? `<span class="mdv-gmail-att-chip" title="${escapeHtmlText(m.attachments.map((a) => a.filename).join(', '))}">📎 ${attCount}</span>` : ''}
          </div>
        </li>`);
    });

    gmailListEl.innerHTML = htmlParts.join('');
  }

  async function loadGmailMessages({
    reset = true,
    refresh = false,
    silent = false,
    explicitQuery = null
  } = {}) {
    if (googleState.gmail.loading) return;
    if (!googleState.connected) {
      renderGoogleAuthCards();
      return;
    }
    googleState.gmail.loading = true;
    if (!silent && gmailErrorEl) gmailErrorEl.hidden = true;
    if (explicitQuery !== null) {
      googleState.gmail.serverQuery = String(explicitQuery || '').trim();
    }

    if (reset && !silent) {
      googleState.gmail.messages = [];
      googleState.gmail.nextPageToken = '';
      googleState.gmail.selectedIdx = -1;
      if (gmailLoadingEl) gmailLoadingEl.hidden = false;
      if (gmailEmptyEl) gmailEmptyEl.hidden = true;
      renderGmailMessagesList();
    }

    try {
      const params = new URLSearchParams({
        filter: googleState.gmail.filter || 'inbox'
      });
      if (googleState.gmail.serverQuery) {
        params.set('q', googleState.gmail.serverQuery);
      }
      if (!reset && googleState.gmail.nextPageToken) {
        params.set('pageToken', googleState.gmail.nextPageToken);
      }
      if (refresh) {
        params.set('refresh', 'true');
      }

      const res = await fetch(`/api/google/gmail/messages?${params.toString()}`, {
        cache: 'no-store'
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) {
        if (data.unauthorized || res.status === 401) {
          googleState.connected = false;
          googleState.showingSettings = false;
          googleState.authError = data.error || 'Sesión de Google expirada.';
          renderGoogleAuthCards();
          return;
        }
        if (!silent && gmailErrorEl) {
          gmailErrorEl.textContent = data.error || 'No se pudieron obtener los correos de Gmail.';
          gmailErrorEl.hidden = false;
        }
        return;
      }

      if (data.email) googleState.email = data.email;
      if (data.name) googleState.name = data.name;
      const incoming = Array.isArray(data.messages) ? data.messages : [];
      if (reset) {
        googleState.gmail.messages = incoming;
      } else {
        const existingKeys = new Set(googleState.gmail.messages.map((m) => m.itemKey));
        for (const m of incoming) {
          if (m?.itemKey && !existingKeys.has(m.itemKey)) {
            googleState.gmail.messages.push(m);
            existingKeys.add(m.itemKey);
          }
        }
      }
      googleState.gmail.nextPageToken = data.nextPageToken || '';
      for (const m of incoming) {
        if (m?.itemKey && googleState.gmail.pinnedMessages.has(m.itemKey)) {
          googleState.gmail.pinnedMessages.set(m.itemKey, m);
        }
      }
    } catch {
      if (!silent && gmailErrorEl) {
        gmailErrorEl.textContent = 'Error de conexión al consultar Gmail.';
        gmailErrorEl.hidden = false;
      }
    } finally {
      googleState.gmail.loading = false;
      if (gmailLoadingEl) gmailLoadingEl.hidden = true;
      renderGoogleAuthCards();
      renderGmailMessagesList();
    }
  }

  async function ensureGmailBootstrapped() {
    renderGoogleAuthCards();
    if (googleState.gmail.loadedOnce) return;
    googleState.gmail.loadedOnce = true;
    await refreshGoogleStatus();
    requestPtyPrewarm(resolveTaskTerminalSpawnSpec());
    if (googleState.connected) {
      await loadGmailMessages({ reset: true });
    }
  }

  async function toggleGmailMessageTerminal(msg) {
    if (!msg?.itemKey) return;
    const existingPaneId = taskTerminals.get(msg.itemKey);
    const existingPane = existingPaneId ? termPanes.get(existingPaneId) : null;

    if (!existingPane) {
      if (existingPaneId) taskTerminals.delete(msg.itemKey);
      const shortSender = (msg.fromName || msg.fromEmail || 'Correo').split(/\s+/)[0].slice(0, 14);
      const spec = resolveTaskTerminalSpawnSpec();
      const newPane = createTerminalPane({
        cwd: spec.cwd,
        wslDistro: spec.wslDistro,
        taskMeta: {
          id: msg.itemKey,
          code: `✉ ${shortSender}`,
          name: msg.subject || 'Correo Gmail',
          url: msg.webUrl || 'https://mail.google.com',
          status: msg.fromName || msg.fromEmail || 'Gmail',
          statusColor: '#ea4335'
        }
      });
      taskTerminals.set(msg.itemKey, newPane.id);
      googleState.gmail.pinnedMessages.set(msg.itemKey, msg);
      mountAndBootTaskPane(newPane, '');
      syncTaskCardAfterTermChange(msg.itemKey);
      scheduleSaveWorkspaceState();
      showToast(`Claude · Correo: ${msg.subject}`);

      try {
        const prepRes = await fetch('/api/google/prepare-context', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            kind: 'gmail',
            message: msg,
            wslDistro: newPane.wslDistro || '',
            isInstabox: Boolean(newPane.instabox)
          })
        });
        const prepData = await prepRes.json().catch(() => ({}));
        if (prepRes.ok && prepData?.shellCommand) {
          newPane.runShellCommand(prepData.shellCommand);
        } else {
          newPane.runShellCommand('claude');
        }
      } catch {
        newPane.runShellCommand('claude');
      }
      return;
    }

    if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      if (existingPane.isHidden) {
        showTerminalPane(existingPane.id);
      } else {
        clearZoomedTerminalPane({ fit: false });
        existingPane.ensureHealthyConnection?.({ afterWake: false });
        setFocusZone('terminal', existingPane.id, false);
        requestAnimationFrame(() => {
          fitAllTerminals(false, { repaint: true });
        });
      }
      return;
    }

    if (existingPane.isHidden) {
      showTerminalPane(existingPane.id);
    } else if (zoomedTermPaneId && zoomedTermPaneId !== existingPane.id) {
      clearZoomedTerminalPane({ fit: false });
      existingPane.ensureHealthyConnection?.({ afterWake: false });
      setFocusZone('terminal', existingPane.id, false);
      requestAnimationFrame(() => {
        fitAllTerminals(false, { repaint: true });
      });
    } else {
      hideTerminalPane(existingPane.id);
    }
  }

  function moveGmailSelection(delta) {
    if (!gmailListEl) return;
    const items = Array.from(gmailListEl.querySelectorAll('.mdv-gmail-item'));
    if (!items.length) return;
    if (googleState.gmail.selectedIdx < 0) {
      googleState.gmail.selectedIdx = 0;
    } else {
      googleState.gmail.selectedIdx = Math.min(
        items.length - 1,
        Math.max(0, googleState.gmail.selectedIdx + delta)
      );
    }
    items.forEach((li, i) => li.classList.toggle('is-selected', i === googleState.gmail.selectedIdx));
    items[googleState.gmail.selectedIdx]?.scrollIntoView({ block: 'nearest' });
  }

  function openSelectedGmailDialog() {
    let sel = gmailListEl?.querySelector('.mdv-gmail-item.is-selected');
    if (!sel) {
      moveGmailSelection(0);
      sel = gmailListEl?.querySelector('.mdv-gmail-item.is-selected');
    }
    const key = sel?.getAttribute('data-gmail-item-key');
    const msg = findGmailMessageByKey(key);
    if (msg) openGmailDetailDialog(msg);
  }

  function toggleSelectedGmailTerminal() {
    let sel = gmailListEl?.querySelector('.mdv-gmail-item.is-selected');
    if (!sel) {
      moveGmailSelection(0);
      sel = gmailListEl?.querySelector('.mdv-gmail-item.is-selected');
    }
    const key = sel?.getAttribute('data-gmail-item-key');
    const msg = findGmailMessageByKey(key);
    if (msg) toggleGmailMessageTerminal(msg);
  }

  function openSelectedGmailMessage() {
    let sel = gmailListEl?.querySelector('.mdv-gmail-item.is-selected');
    if (!sel) {
      moveGmailSelection(0);
      sel = gmailListEl?.querySelector('.mdv-gmail-item.is-selected');
    }
    const url = sel?.getAttribute('data-gmail-url');
    if (url) openExternalUrl(url);
  }

  // ---- Gmail detail dialog (hilo completo, adjuntos, marcar como leído) ----
  function formatBytes(n) {
    const v = Number(n || 0);
    if (v < 1024) return `${v} B`;
    if (v < 1024 * 1024) return `${(v / 1024).toFixed(v < 10240 ? 1 : 0)} KB`;
    return `${(v / 1048576).toFixed(1)} MB`;
  }

  function formatGmailFullDate(m) {
    const ms = Number(m?.internalDateMs || 0);
    if (ms) {
      try {
        return new Date(ms).toLocaleString('es-ES', { dateStyle: 'medium', timeStyle: 'short' });
      } catch {}
    }
    return m?.dateHeader || '';
  }

  function buildGmailHtmlSrcdoc(html) {
    const csp =
      "default-src 'none'; style-src 'unsafe-inline'; img-src data:; font-src data:";
    const stripped = String(html || '')
      .replace(/<script[\s\S]*?<\/script>/gi, '')
      .replace(/<iframe[\s\S]*?<\/iframe>/gi, '')
      .replace(/<object[\s\S]*?<\/object>/gi, '')
      .replace(/<embed[^>]*>/gi, '');
    return `<!DOCTYPE html><html><head><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="${csp}"><base target="_blank"><style>html,body{margin:0;padding:8px;background:#fff;color:#111;font:14px/1.45 -apple-system,Segoe UI,Roboto,sans-serif;word-break:break-word}img{max-width:100%;height:auto}table{max-width:100%}a{color:#1a56db}</style></head><body>${stripped}</body></html>`;
  }

  function markGmailThreadReadLocally(threadId) {
    for (const m of googleState.gmail.messages) {
      if (m.threadId === threadId) m.isUnread = false;
    }
    for (const m of googleState.gmail.pinnedMessages.values()) {
      if (m.threadId === threadId) m.isUnread = false;
    }
    for (const m of googleState.gmail.messages) {
      if (m.threadId === threadId && m.id) gnotify.seenMailIds.add(m.id);
    }
    persistGnotifyState();
    renderGmailMessagesList();
  }

  function openOrFocusGmailTerminal(msg) {
    const pid = taskTerminals.get(msg.itemKey);
    const p = pid ? termPanes.get(pid) : null;
    if (p && !p.isHidden) {
      if (p.tabId && p.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(p.tabId, { focus: false, announce: false });
      }
      setFocusZone('terminal', p.id, false);
    } else {
      toggleGmailMessageTerminal(msg);
    }
  }

  async function openGmailDetailDialog(msg) {
    if (!msg || !modalEl || !modalBodyEl) return;
    dismissMailNotificationsByIds(msg.id, msg.threadId);
    const dlg = {
      msg,
      messages: [msg],
      total: 1,
      expanded: new Set(),
      htmlMode: new Set(),
      needsReconnect: false,
      loading: true,
      error: '',
      downloading: new Set(),
      closed: false
    };

    const render = () => {
      if (dlg.closed) return;
      const last = dlg.messages.length - 1;
      const msgsHtml = dlg.messages
        .map((m, idx) => {
          const isOpen = idx === last || dlg.expanded.has(idx);
          const showHtml = dlg.htmlMode.has(idx) && m.bodyHtml;
          const bodyHtml = showHtml
            ? `<iframe class="mdv-mail-html" data-mail-iframe="${idx}" sandbox="allow-same-origin" referrerpolicy="no-referrer"></iframe>`
            : `<pre class="mdv-mail-body">${escapeHtmlText((m.bodyText || m.snippet || '').trim() || '(Sin contenido de texto)')}</pre>`;
          const attHtml =
            Array.isArray(m.attachments) && m.attachments.length
              ? `<div class="mdv-mail-atts"><div class="mdv-mail-atts-title">Adjuntos (${m.attachments.length})</div>${m.attachments
                  .map((a, ai) => {
                    const key = `${idx}:${ai}`;
                    const busy = dlg.downloading.has(key);
                    return `<div class="mdv-mail-att"><span class="mdv-mail-att-name" title="${escapeHtmlText(a.filename)}">📎 ${escapeHtmlText(a.filename)}</span><span class="mdv-mail-att-size">${escapeHtmlText(formatBytes(a.size))}</span><button type="button" class="mdv-pane-btn" data-mail-dl="${key}"${busy ? ' disabled' : ''}>${busy ? 'Descargando…' : 'Descargar'}</button></div>`;
                  })
                  .join('')}</div>`
              : '';
          const toggleHtml = m.bodyHtml
            ? `<button type="button" class="mdv-pane-btn" data-mail-html-toggle="${idx}">${showHtml ? 'Ver texto limpio' : 'Ver con formato (HTML)'}</button>`
            : '';
          return `
            <details class="mdv-mail-msg" data-mail-msg="${idx}"${isOpen ? ' open' : ''}>
              <summary>
                <strong>${escapeHtmlText(m.fromName || m.fromEmail || m.from || 'Remitente')}</strong>
                <span class="mdv-mail-msg-date">${escapeHtmlText(formatGmailFullDate(m))}</span>
                ${isOpen ? '' : `<span class="mdv-mail-msg-snip">${escapeHtmlText((m.snippet || '').slice(0, 90))}</span>`}
              </summary>
              <div class="mdv-mail-msg-meta">
                <div><span>De</span> ${escapeHtmlText(m.from || '')}</div>
                ${m.to ? `<div><span>Para</span> ${escapeHtmlText(m.to)}</div>` : ''}
                ${m.cc ? `<div><span>CC</span> ${escapeHtmlText(m.cc)}</div>` : ''}
              </div>
              <div class="mdv-mail-msg-actions">${toggleHtml}</div>
              ${bodyHtml}
              ${attHtml}
            </details>`;
        })
        .join('');

      const subject = dlg.messages[last]?.subject || msg.subject || '(Sin asunto)';
      const wrap = document.createElement('div');
      wrap.className = 'mdv-mail-dialog';
      wrap.innerHTML = `
        <div class="mdv-mail-head">
          <h3 class="mdv-mail-subject">${escapeHtmlText(subject)}</h3>
          <button type="button" class="mdv-notify-close" data-mail-close title="Cerrar (Esc)">✕</button>
        </div>
        ${dlg.needsReconnect ? `<div class="mdv-cu-error">Para marcar el correo como leído en Gmail debes reconectar tu cuenta (nuevo permiso). <button type="button" class="mdv-pane-btn" data-mail-reconnect>Reconectar Google</button></div>` : ''}
        ${dlg.error ? `<div class="mdv-cu-error">${escapeHtmlText(dlg.error)}</div>` : ''}
        ${dlg.total > dlg.messages.length ? `<div class="mdv-mail-note">Mostrando los últimos ${dlg.messages.length} de ${dlg.total} mensajes del hilo.</div>` : ''}
        ${dlg.loading ? '<div class="mdv-mail-note">Cargando el hilo completo…</div>' : ''}
        <div class="mdv-mail-thread">${msgsHtml}</div>
        <div class="mdv-mail-foot">
          <button type="button" class="mdv-cu-primary-btn" data-mail-claude>✦ Abrir con Claude</button>
          <button type="button" class="mdv-pane-btn" data-mail-gmail>Ver en Gmail ↗</button>
          <button type="button" class="mdv-pane-btn" data-mail-close style="margin-left:auto">Cerrar</button>
        </div>`;
      modalBodyEl.replaceChildren(wrap);

      wrap.querySelectorAll('details.mdv-mail-msg').forEach((d) => {
        d.addEventListener('toggle', () => {
          const i = Number(d.getAttribute('data-mail-msg'));
          if (d.open) dlg.expanded.add(i);
          else dlg.expanded.delete(i);
        });
      });
      wrap.querySelectorAll('iframe[data-mail-iframe]').forEach((fr) => {
        const i = Number(fr.getAttribute('data-mail-iframe'));
        fr.srcdoc = buildGmailHtmlSrcdoc(dlg.messages[i]?.bodyHtml || '');
        fr.addEventListener('load', () => {
          try {
            const doc = fr.contentDocument;
            if (!doc) return;
            doc.addEventListener('click', (ev) => {
              const a = ev.target.closest?.('a[href]');
              if (!a) return;
              ev.preventDefault();
              const href = a.getAttribute('href') || '';
              if (/^https?:\/\//i.test(href)) openBrowserPicker(href);
            });
            fr.style.height = `${Math.min(900, Math.max(120, doc.documentElement.scrollHeight + 8))}px`;
          } catch {}
        });
      });

      wrap.addEventListener('click', async (e) => {
        if (e.target.closest('[data-mail-close]')) {
          closeDialog();
          return;
        }
        if (e.target.closest('[data-mail-claude]')) {
          closeDialog();
          openOrFocusGmailTerminal(msg);
          return;
        }
        if (e.target.closest('[data-mail-gmail]')) {
          openExternalUrl(msg.webUrl || 'https://mail.google.com');
          return;
        }
        if (e.target.closest('[data-mail-reconnect]')) {
          closeDialog();
          switchSideTab('mail', { focusTab: false, announce: false });
          googleState.showingSettings = true;
          renderGoogleAuthCards();
          showToast('Pulsa «Reconectar cuenta de Google» para otorgar el permiso');
          return;
        }
        const tog = e.target.closest('[data-mail-html-toggle]');
        if (tog) {
          const i = Number(tog.getAttribute('data-mail-html-toggle'));
          if (dlg.htmlMode.has(i)) dlg.htmlMode.delete(i);
          else dlg.htmlMode.add(i);
          render();
          return;
        }
        const dl = e.target.closest('[data-mail-dl]');
        if (dl) {
          const [mi, ai] = dl.getAttribute('data-mail-dl').split(':').map(Number);
          const att = dlg.messages[mi]?.attachments?.[ai];
          if (!att) return;
          const key = `${mi}:${ai}`;
          dlg.downloading.add(key);
          render();
          try {
            const res = await fetch('/api/google/gmail/attachment', {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({
                messageId: att.messageId,
                attachmentId: att.attachmentId,
                filename: att.filename
              })
            });
            const data = await res.json().catch(() => ({}));
            if (res.ok && data.ok) {
              showGoogleNotification({
                kind: 'download',
                title: `Guardado: ${data.fileName || att.filename}`,
                body: data.path,
                actions: [
                  {
                    label: 'Abrir archivo',
                    primary: true,
                    run: () =>
                      fetch('/api/open-path', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ path: data.path, reveal: false })
                      })
                  },
                  {
                    label: 'Mostrar en carpeta',
                    run: () =>
                      fetch('/api/open-path', {
                        method: 'POST',
                        headers: { 'Content-Type': 'application/json' },
                        body: JSON.stringify({ path: data.path, reveal: true })
                      })
                  }
                ],
                ttlMs: 20000
              });
            } else {
              dlg.error = data.error || `No se pudo descargar ${att.filename}`;
            }
          } catch {
            dlg.error = `Error de red al descargar ${att.filename}`;
          }
          dlg.downloading.delete(key);
          render();
        }
      });
    };

    const closeDialog = () => {
      dlg.closed = true;
      modalEl.hidden = true;
      modalBodyEl.replaceChildren();
      if (focusZone === 'terminal') activeTermPane()?.term?.focus?.();
    };

    if (document.activeElement?.closest?.('.xterm')) document.activeElement.blur();
    render();
    modalEl.hidden = false;

    // 1) Marcar como leído (inmediato)
    if (msg.isUnread) {
      fetch('/api/google/gmail/mark-read', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ threadId: msg.threadId })
      })
        .then((r) => r.json().catch(() => ({})))
        .then((data) => {
          if (data?.ok) {
            markGmailThreadReadLocally(msg.threadId);
            msg.isUnread = false;
          } else if (data?.needsReconnect) {
            googleState.gmail.canModify = false;
            dlg.needsReconnect = true;
            render();
          }
        })
        .catch(() => {});
    }

    // 2) Cargar el hilo completo
    try {
      const res = await fetch(
        `/api/google/gmail/thread?threadId=${encodeURIComponent(msg.threadId)}`,
        { cache: 'no-store' }
      );
      const data = await res.json().catch(() => ({}));
      if (res.ok && data.ok && Array.isArray(data.messages) && data.messages.length) {
        dlg.messages = data.messages;
        dlg.total = data.totalInThread || data.messages.length;
        googleState.gmail.canModify = Boolean(data.canModifyMail);
      } else if (!res.ok) {
        dlg.error = data.error || 'No se pudo cargar el hilo completo.';
      }
    } catch {
      dlg.error = 'Error de red al cargar el hilo.';
    }
    dlg.loading = false;
    render();
  }

  // Toolbar & Filter Listeners for Calendar & Gmail
  gcalRefreshBtn?.addEventListener('click', () => {
    if (!googleState.connected) {
      refreshGoogleStatus();
      return;
    }
    loadGoogleCalendarEvents({ silent: false });
  });

  gcalSettingsBtn?.addEventListener('click', () => {
    googleState.showingSettings = !googleState.showingSettings;
    googleState.authError = '';
    renderGoogleAuthCards();
  });

  gcalRangeSelect?.addEventListener('change', (e) => {
    googleState.calendar.range = e.target.value || 'upcoming';
    localStorage.setItem('mdv-gcal-range', googleState.calendar.range);
    googleState.calendar.selectedIdx = -1;
    gcalRangeCombobox?.syncFromSelect();
    loadGoogleCalendarEvents({ silent: false });
  });

  gcalSearchInput?.addEventListener('input', () => {
    googleState.calendar.selectedIdx = -1;
    renderGoogleCalendarList();
  });

  gcalSearchClearBtn?.addEventListener('mousedown', (e) => e.preventDefault());
  gcalSearchClearBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (gcalSearchInput) {
      gcalSearchInput.value = '';
      googleState.calendar.selectedIdx = -1;
      renderGoogleCalendarList();
      gcalSearchInput.focus();
    }
  });

  gcalListEl?.addEventListener('click', (e) => {
    const killBtn = e.target.closest('[data-gcal-kill-term]');
    if (killBtn) {
      e.stopPropagation();
      const key = killBtn.getAttribute('data-gcal-kill-term');
      const pid = key ? taskTerminals.get(key) : null;
      if (pid) closeTerminalPane(pid);
      return;
    }
    const openEl = e.target.closest('[data-gcal-open-url]');
    if (openEl) {
      e.stopPropagation();
      const url = openEl.getAttribute('data-gcal-open-url');
      if (url) openExternalUrl(url);
      return;
    }
    const cardEl = e.target.closest('.mdv-gcal-item[data-gcal-item-key]');
    if (cardEl) {
      const idx = Number(cardEl.getAttribute('data-gcal-idx') ?? -1);
      if (idx >= 0) googleState.calendar.selectedIdx = idx;
      const key = cardEl.getAttribute('data-gcal-item-key');
      const ev = findGoogleCalendarEventByKey(key);
      if (!ev) return;
      if (e.target.closest('.mdv-cu-term-badge')) toggleGoogleCalendarTerminal(ev);
      else openCalendarEventDialog(ev);
    }
  });

  gmailRefreshBtn?.addEventListener('click', () => {
    if (!googleState.connected) {
      refreshGoogleStatus();
      return;
    }
    loadGmailMessages({ reset: true, refresh: true });
  });

  gmailSettingsBtn?.addEventListener('click', () => {
    googleState.showingSettings = !googleState.showingSettings;
    googleState.authError = '';
    renderGoogleAuthCards();
  });

  gmailFilterSelect?.addEventListener('change', (e) => {
    googleState.gmail.filter = e.target.value || 'inbox';
    localStorage.setItem('mdv-gmail-filter', googleState.gmail.filter);
    googleState.gmail.selectedIdx = -1;
    gmailFilterCombobox?.syncFromSelect();
    loadGmailMessages({ reset: true });
  });

  gmailSearchInput?.addEventListener('input', () => {
    const val = (gmailSearchInput.value || '').trim();
    if (!val && googleState.gmail.serverQuery) {
      googleState.gmail.serverQuery = '';
      loadGmailMessages({ reset: true });
      return;
    }
    googleState.gmail.selectedIdx = -1;
    renderGmailMessagesList();
  });

  gmailSearchInput?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      const val = (gmailSearchInput.value || '').trim();
      loadGmailMessages({ reset: true, explicitQuery: val });
    }
  });

  gmailQueryBtn?.addEventListener('click', () => {
    const val = (gmailSearchInput?.value || '').trim();
    loadGmailMessages({ reset: true, explicitQuery: val });
  });

  gmailSearchClearBtn?.addEventListener('mousedown', (e) => e.preventDefault());
  gmailSearchClearBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (!gmailSearchInput) return;
    const hadServerQ = Boolean(googleState.gmail.serverQuery);
    gmailSearchInput.value = '';
    googleState.gmail.serverQuery = '';
    googleState.gmail.selectedIdx = -1;
    if (hadServerQ) {
      loadGmailMessages({ reset: true, explicitQuery: '' });
    } else {
      renderGmailMessagesList();
    }
    gmailSearchInput.focus();
  });

  gmailLoadMoreBtn?.addEventListener('click', () => {
    loadGmailMessages({ reset: false });
  });

  gmailListEl?.addEventListener('click', (e) => {
    const killBtn = e.target.closest('[data-gmail-kill-term]');
    if (killBtn) {
      e.stopPropagation();
      const key = killBtn.getAttribute('data-gmail-kill-term');
      const pid = key ? taskTerminals.get(key) : null;
      if (pid) closeTerminalPane(pid);
      return;
    }
    const openEl = e.target.closest('[data-gmail-open-url]');
    if (openEl) {
      e.stopPropagation();
      const url = openEl.getAttribute('data-gmail-open-url');
      if (url) openExternalUrl(url);
      return;
    }
    const cardEl = e.target.closest('.mdv-gmail-item[data-gmail-item-key]');
    if (cardEl) {
      const idx = Number(cardEl.getAttribute('data-gmail-idx') ?? -1);
      if (idx >= 0) googleState.gmail.selectedIdx = idx;
      const key = cardEl.getAttribute('data-gmail-item-key');
      const msg = findGmailMessageByKey(key);
      if (!msg) return;
      if (e.target.closest('.mdv-cu-term-badge')) toggleGmailMessageTerminal(msg);
      else openGmailDetailDialog(msg);
    }
  });

  // -------------------------------------------------------------------------
  // GOOGLE NOTIFICATIONS: event reminders (15 min / 2 min) + new unread inbox mail
  // Works regardless of the active side tab (dedicated lightweight polling).
  // -------------------------------------------------------------------------
  const GNOTIFY_POLL_MS = 30000;
  const GNOTIFY_TICK_MS = 15000;
  const GMAIL_NOTIFY_MAX_AGE_MS = 2 * 24 * 60 * 60 * 1000;

  // Solo se notifican correos de los últimos 2 días (sin fecha válida se consideran antiguos).
  function isMailRecentForNotify(m, nowMs = Date.now()) {
    const t = Number(m?.internalDateMs);
    return Number.isFinite(t) && t > 0 && nowMs - t <= GMAIL_NOTIFY_MAX_AGE_MS;
  }

  const gnotify = {
    events: [],
    firedReminders: new Set(),
    seenMailIds: new Set(),
    mailBaselineDone: false,
    polling: false
  };

  try {
    const rawFired = JSON.parse(localStorage.getItem('mdv-gnotify-fired') || '[]');
    if (Array.isArray(rawFired)) rawFired.forEach((k) => gnotify.firedReminders.add(String(k)));
    const rawSeen = JSON.parse(localStorage.getItem('mdv-gnotify-seen-mail') || '[]');
    if (Array.isArray(rawSeen)) {
      rawSeen.forEach((k) => gnotify.seenMailIds.add(String(k)));
      gnotify.mailBaselineDone = rawSeen.length > 0;
    }
  } catch {}

  function persistGnotifyState() {
    try {
      localStorage.setItem(
        'mdv-gnotify-fired',
        JSON.stringify(Array.from(gnotify.firedReminders).slice(-300))
      );
      localStorage.setItem(
        'mdv-gnotify-seen-mail',
        JSON.stringify(Array.from(gnotify.seenMailIds).slice(-500))
      );
    } catch {}
  }

  function getGnotifyStackEl() {
    let el = document.getElementById('mdv-notify-stack');
    if (!el) {
      el = document.createElement('div');
      el.id = 'mdv-notify-stack';
      el.className = 'mdv-notify-stack';
      el.innerHTML = `
        <div class="mdv-notify-list" data-notify-list></div>
        <div class="mdv-notify-stack-bar" data-notify-bar hidden>
          <span class="mdv-notify-stack-count" data-notify-count></span>
          <button type="button" class="mdv-pane-btn mdv-notify-skip-all" data-notify-dismiss-all>Saltar todas</button>
        </div>`;
      el.addEventListener('click', (e) => {
        if (e.target.closest('[data-notify-dismiss-all]')) {
          dismissAllGoogleNotifications();
        }
      });
      document.body.appendChild(el);
    }
    return el;
  }

  function syncGnotifyStackBar() {
    const stack = document.getElementById('mdv-notify-stack');
    if (!stack) return;
    const list = stack.querySelector('[data-notify-list]');
    const bar = stack.querySelector('[data-notify-bar]');
    const countEl = stack.querySelector('[data-notify-count]');
    if (!list || !bar) return;
    const cards = list.querySelectorAll('.mdv-notify-card');
    const total = cards.length;
    const hasPersistent = list.querySelector('.mdv-notify-card.is-persistent') !== null;
    const showBar = total >= 2 || (hasPersistent && total >= 1);
    bar.hidden = !showBar;
    if (countEl && showBar) {
      countEl.textContent = total === 1 ? '1 notificación' : `${total} notificaciones`;
    }
  }

  function dismissAllGoogleNotifications() {
    const stack = document.getElementById('mdv-notify-stack');
    if (!stack) return;
    const list = stack.querySelector('[data-notify-list]');
    if (!list) return;
    for (const card of Array.from(list.querySelectorAll('.mdv-notify-card'))) {
      if (typeof card._mdvDismiss === 'function') {
        card._mdvDismiss();
      } else {
        card.remove();
      }
    }
    syncGnotifyStackBar();
  }

  function dismissMailNotificationsByIds(mailId, threadId) {
    const stack = document.getElementById('mdv-notify-stack');
    if (!stack) return;
    const list = stack.querySelector('[data-notify-list]');
    if (!list) return;
    for (const card of Array.from(list.querySelectorAll('.mdv-notify-card.is-mail'))) {
      const cid = card.dataset.notifyMailId || '';
      const ctid = card.dataset.notifyThreadId || '';
      if ((mailId && cid === mailId) || (threadId && ctid === threadId)) {
        if (typeof card._mdvDismiss === 'function') card._mdvDismiss();
        else card.remove();
      }
    }
    syncGnotifyStackBar();
  }

  function showGoogleNotification({
    kind,
    title,
    body,
    actions = [],
    ttlMs = 25000,
    persist = false,
    mailId = '',
    threadId = ''
  }) {
    const stack = getGnotifyStackEl();
    const list = stack.querySelector('[data-notify-list]') || stack;
    if (mailId && list.querySelector(`.mdv-notify-card[data-notify-mail-id="${CSS.escape(mailId)}"]`)) {
      return;
    }
    const card = document.createElement('div');
    card.className = `mdv-notify-card is-${kind}${persist ? ' is-persistent' : ''}`;
    if (mailId) card.dataset.notifyMailId = mailId;
    if (threadId) card.dataset.notifyThreadId = threadId;
    const actionsHtml = actions
      .map(
        (a, i) =>
          `<button type="button" class="mdv-pane-btn${a.primary ? ' mdv-notify-primary' : ''}" data-notify-action="${i}">${escapeHtmlText(a.label)}</button>`
      )
      .join('');
    card.innerHTML = `
      <div class="mdv-notify-head">
        <span class="mdv-notify-kind">${kind === 'mail' ? '✉ Correo nuevo' : kind === 'download' ? '⬇ Descarga' : kind === 'md' ? 'Markdown' : '📅 Evento'}</span>
        <button type="button" class="mdv-notify-close" data-notify-close title="Cerrar">✕</button>
      </div>
      <div class="mdv-notify-title">${escapeHtmlText(title)}</div>
      ${body ? `<div class="mdv-notify-body">${escapeHtmlText(body)}</div>` : ''}
      ${actionsHtml ? `<div class="mdv-notify-actions">${actionsHtml}</div>` : ''}`;
    let timer = 0;
    const dismiss = () => {
      if (timer) {
        clearTimeout(timer);
        timer = 0;
      }
      card.remove();
      syncGnotifyStackBar();
    };
    card._mdvDismiss = dismiss;
    if (!persist && ttlMs > 0) {
      timer = setTimeout(dismiss, ttlMs);
    }
    card.addEventListener('click', (e) => {
      if (e.target.closest('[data-notify-close]')) {
        dismiss();
        return;
      }
      const btn = e.target.closest('[data-notify-action]');
      if (btn) {
        const act = actions[Number(btn.getAttribute('data-notify-action'))];
        dismiss();
        try {
          act?.run?.();
        } catch {}
      }
    });
    list.appendChild(card);
    // Only cap transient (non-persistent) notifications; persistent mail notifications stay stacked until viewed/skipped
    const transient = Array.from(list.querySelectorAll('.mdv-notify-card:not(.is-persistent)'));
    while (transient.length > 4) {
      const old = transient.shift();
      if (typeof old?._mdvDismiss === 'function') old._mdvDismiss();
      else old?.remove();
    }
    syncGnotifyStackBar();
    list.scrollTop = list.scrollHeight;
  }

  let activeEventAlertCleanup = null;

  function playEventAlertChime() {
    try {
      const AudioCtx = window.AudioContext || window.webkitAudioContext;
      if (!AudioCtx) return;
      const ctx = new AudioCtx();
      const now = ctx.currentTime;
      const notes = [
        { freq: 659.25, start: 0, dur: 0.16 },
        { freq: 880.0, start: 0.18, dur: 0.28 }
      ];
      for (const n of notes) {
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = 'sine';
        osc.frequency.setValueAtTime(n.freq, now + n.start);
        gain.gain.setValueAtTime(0.0001, now + n.start);
        gain.gain.exponentialRampToValueAtTime(0.11, now + n.start + 0.02);
        gain.gain.exponentialRampToValueAtTime(0.0001, now + n.start + n.dur);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(now + n.start);
        osc.stop(now + n.start + n.dur + 0.02);
      }
      setTimeout(() => {
        try {
          ctx.close();
        } catch {}
      }, 900);
    } catch {}
  }

  function formatImminentCountdown(msLeft) {
    if (msLeft <= 0) return '¡Comienza ahora!';
    const totalSec = Math.ceil(msLeft / 1000);
    const m = Math.floor(totalSec / 60);
    const s = totalSec % 60;
    return `Comienza en ${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`;
  }

  function openEventImminentAlertDialog(ev, startMs) {
    if (!ev) return;
    if (activeEventAlertCleanup) {
      activeEventAlertCleanup();
      activeEventAlertCleanup = null;
    }

    const timeSpec = formatCalendarEventTimePill(ev);
    const attendees = Array.isArray(ev.attendees) ? ev.attendees : [];
    const attNames = attendees
      .map((a) => a?.displayName || a?.email || '')
      .filter(Boolean);
    const attSummary =
      attNames.length > 0
        ? `${attNames.slice(0, 4).join(', ')}${attNames.length > 4 ? ` y ${attNames.length - 4} más` : ''}`
        : '';
    const descPreview = String(ev.description || '')
      .replace(/<[^>]+>/g, ' ')
      .replace(/\s+/g, ' ')
      .trim()
      .slice(0, 260);

    const backdrop = document.createElement('div');
    backdrop.className = 'mdv-event-alert-backdrop';
    backdrop.setAttribute('role', 'alertdialog');
    backdrop.setAttribute('aria-modal', 'true');
    backdrop.innerHTML = `
      <div class="mdv-event-alert-dialog">
        <div class="mdv-event-alert-top">
          <span class="mdv-event-alert-badge">
            <span class="mdv-event-alert-dot" aria-hidden="true"></span>
            <span data-alert-countdown>${escapeHtmlText(formatImminentCountdown(startMs - Date.now()))}</span>
          </span>
          <button type="button" class="mdv-notify-close" data-alert-close title="Cerrar (Esc)">✕</button>
        </div>
        <h2 class="mdv-event-alert-title">${escapeHtmlText(ev.summary || 'Evento próximo')}</h2>
        <div class="mdv-event-alert-meta">
          <div class="mdv-event-alert-row">
            <span class="mdv-event-alert-icon">🕒</span>
            <span>${escapeHtmlText(timeSpec.text || '')}</span>
          </div>
          ${ev.location ? `<div class="mdv-event-alert-row"><span class="mdv-event-alert-icon">📍</span><span>${escapeHtmlText(ev.location)}</span></div>` : ''}
          ${ev.meetUrl ? `<div class="mdv-event-alert-row"><span class="mdv-event-alert-icon">🎥</span><span class="mdv-event-alert-link">${escapeHtmlText(ev.meetUrl)}</span></div>` : ''}
          ${attSummary ? `<div class="mdv-event-alert-row"><span class="mdv-event-alert-icon">👥</span><span>${escapeHtmlText(attSummary)}</span></div>` : ''}
        </div>
        ${descPreview ? `<div class="mdv-event-alert-desc">${escapeHtmlText(descPreview)}${String(ev.description || '').length > 260 ? '…' : ''}</div>` : ''}
        <div class="mdv-event-alert-actions">
          ${ev.meetUrl ? `<button type="button" class="mdv-event-alert-btn is-primary" data-alert-meet>🎥 Unirse a la reunión</button>` : ''}
          <button type="button" class="mdv-event-alert-btn${ev.meetUrl ? '' : ' is-primary'}" data-alert-claude>✦ Abrir con Claude</button>
          <button type="button" class="mdv-event-alert-btn" data-alert-details>Ver detalles</button>
          <button type="button" class="mdv-event-alert-btn is-ghost" data-alert-close>Entendido</button>
        </div>
      </div>`;

    const countdownEl = backdrop.querySelector('[data-alert-countdown]');
    const tickTimer = setInterval(() => {
      if (!backdrop.isConnected) return;
      const left = startMs - Date.now();
      if (countdownEl) {
        countdownEl.textContent = formatImminentCountdown(left);
      }
      backdrop.classList.toggle('is-started', left <= 0);
    }, 1000);

    const onKeyDown = (e) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        closeDialog();
      }
    };

    const closeDialog = () => {
      clearInterval(tickTimer);
      document.removeEventListener('keydown', onKeyDown, true);
      backdrop.remove();
      if (activeEventAlertCleanup === closeDialog) {
        activeEventAlertCleanup = null;
      }
    };

    activeEventAlertCleanup = closeDialog;
    document.addEventListener('keydown', onKeyDown, true);
    backdrop.addEventListener('click', (e) => {
      if (e.target === backdrop || e.target.closest('[data-alert-close]')) {
        closeDialog();
        return;
      }
      if (e.target.closest('[data-alert-meet]') && ev.meetUrl) {
        openExternalUrl(ev.meetUrl);
        closeDialog();
        return;
      }
      if (e.target.closest('[data-alert-claude]')) {
        closeDialog();
        toggleGoogleCalendarTerminal(ev);
        return;
      }
      if (e.target.closest('[data-alert-details]')) {
        closeDialog();
        if (typeof openCalendarEventDialog === 'function') {
          openCalendarEventDialog(ev);
        }
      }
    });

    document.body.appendChild(backdrop);
    playEventAlertChime();
  }

  function checkGoogleEventReminders() {
    if (!googleState.connected) return;
    const nowMs = Date.now();
    for (const ev of gnotify.events) {
      if (!ev || ev.isAllDay || ev.selfResponseStatus === 'declined') continue;
      const startMs = parseEventStartMs(ev);
      if (!startMs) continue;
      const leftMs = startMs - nowMs;
      if (leftMs <= 0 || leftMs > 15 * 60000) continue;
      const stage = leftMs <= 2 * 60000 ? '2' : '15';
      const key15 = `${ev.itemKey}:15:${startMs}`;
      const key2 = `${ev.itemKey}:2:${startMs}`;
      const fireKey = stage === '2' ? key2 : key15;
      if (gnotify.firedReminders.has(fireKey)) continue;
      gnotify.firedReminders.add(key15);
      if (stage === '2') gnotify.firedReminders.add(key2);
      persistGnotifyState();

      if (stage === '2') {
        openEventImminentAlertDialog(ev, startMs);
        continue;
      }

      const mins = Math.max(1, Math.round(leftMs / 60000));
      const timeSpec = formatCalendarEventTimePill(ev);
      const actions = [];
      if (ev.meetUrl) {
        actions.push({
          label: '🎥 Unirse a Meet',
          primary: false,
          run: () => openExternalUrl(ev.meetUrl)
        });
      }
      actions.push({
        label: '✦ Abrir con Claude',
        run: () => toggleGoogleCalendarTerminal(ev)
      });
      showGoogleNotification({
        kind: 'calendar',
        title: `${ev.summary} — en ${mins} min`,
        body: `${timeSpec.text}${ev.meetUrl ? '\n' + ev.meetUrl : ''}${ev.location ? ' · ' + ev.location : ''}`,
        actions,
        ttlMs: 30000
      });
    }
  }

  async function pollGoogleNotifications() {
    if (gnotify.polling || !googleState.connected || document.visibilityState === 'hidden') return;
    gnotify.polling = true;
    try {
      // 1) Calendar: upcoming window (next 14 days) just for reminders
      try {
        const bounds = computeCalendarRangeIsoBounds('upcoming');
        const params = new URLSearchParams({
          range: 'upcoming',
          timeMin: new Date().toISOString(),
          timeMax: bounds.timeMax
        });
        const res = await fetch(`/api/google/calendar/events?${params.toString()}`, {
          cache: 'no-store'
        });
        const data = await res.json().catch(() => ({}));
        if (res.ok && data.ok && Array.isArray(data.events)) {
          gnotify.events = data.events;
        } else if (data.unauthorized || res.status === 401) {
          return;
        }
      } catch {}
      checkGoogleEventReminders();

      // 2) Gmail: new unread messages in Inbox since the last poll
      try {
        const res = await fetch('/api/google/gmail/messages?filter=unread', { cache: 'no-store' });
        const data = await res.json().catch(() => ({}));
        if (res.ok && data.ok && Array.isArray(data.messages)) {
          const nowMs = Date.now();
          const fresh = data.messages.filter(
            (m) => m?.id && !gnotify.seenMailIds.has(m.id) && isMailRecentForNotify(m, nowMs)
          );
          const wasBaseline = !gnotify.mailBaselineDone;
          for (const m of data.messages) {
            if (m?.id) gnotify.seenMailIds.add(m.id);
          }
          gnotify.mailBaselineDone = true;
          persistGnotifyState();
          if (!wasBaseline && fresh.length > 0) {
            const orderedFresh = fresh.slice(0, 12).reverse();
            for (const m of orderedFresh) {
              showGoogleNotification({
                kind: 'mail',
                persist: true,
                mailId: m.id || '',
                threadId: m.threadId || '',
                title: m.subject || '(Sin asunto)',
                body: `De: ${m.fromName || m.fromEmail || m.from || '—'}${m.snippet ? '\n' + String(m.snippet).slice(0, 140) : ''}`,
                actions: [
                  { label: '📖 Ver correo', primary: true, run: () => openGmailDetailDialog(m) },
                  { label: '✦ Abrir con Claude', run: () => toggleGmailMessageTerminal(m) },
                  { label: 'Ver en Gmail ↗', run: () => openExternalUrl(m.webUrl || 'https://mail.google.com') }
                ]
              });
            }
            if (googleState.gmail.loadedOnce && activeSideTab === 'mail') {
              loadGmailMessages({ reset: true, silent: true });
            }
          }
        }
      } catch {}
    } finally {
      gnotify.polling = false;
    }
  }

  setInterval(pollGoogleNotifications, GNOTIFY_POLL_MS);
  setInterval(checkGoogleEventReminders, GNOTIFY_TICK_MS);
  setTimeout(pollGoogleNotifications, 4000);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') pollGoogleNotifications();
  });

  const GOOGLE_LIVE_RELOAD_MS = 60000;
  setInterval(() => {
    if (!googleState.connected || document.visibilityState === 'hidden') return;
    if (googleState.calendar.loadedOnce) {
      loadGoogleCalendarEvents({ silent: true });
    }
    if (googleState.gmail.loadedOnce) {
      loadGmailMessages({ reset: true, silent: true });
    }
  }, GOOGLE_LIVE_RELOAD_MS);

  // =========================================================================
  // GITHUB SIDEBAR TAB (PROJECTS, OPEN BRANCHES, PR STATUS & TEAM FILTER)
  // =========================================================================
  function githubItemHasOpenTerminal(itemKey) {
    if (!itemKey) return false;
    const pid = taskTerminals.get(itemKey);
    return Boolean(pid && termPanes.has(pid));
  }

  function formatGitHubTokenSourceLabel(src) {
    if (src === 'saved') return 'Token guardado en mdv';
    if (src === 'gh_cli') return 'GitHub CLI (gh auth)';
    if (src === 'env') return 'Variable GH_TOKEN / GITHUB_TOKEN';
    if (src === 'mcp') return 'Configuración MCP local';
    return 'Sesión detectada';
  }

  function renderGitHubViewMode() {
    const showAuth = !ghState.connected || ghState.showingSettings;
    if (ghAuthViewEl) ghAuthViewEl.hidden = !showAuth;
    if (ghBranchesViewEl) ghBranchesViewEl.hidden = showAuth;

    if (ghBackBtn) ghBackBtn.hidden = !ghState.connected;
    if (ghDisconnectBtn) ghDisconnectBtn.hidden = !ghState.hasSavedToken;
    if (ghConnectBtn) {
      ghConnectBtn.textContent = ghState.hasSavedToken
        ? 'Actualizar token guardado'
        : ghState.connected
          ? 'Guardar token personalizado'
          : 'Conectar cuenta';
    }

    if (ghAccountStatusEl) {
      if (ghState.connected) {
        const loginTxt = ghState.viewer?.login ? `@${ghState.viewer.login}` : 'Cuenta activa';
        const nameTxt = ghState.viewer?.name ? ` (${ghState.viewer.name})` : '';
        const srcTxt = formatGitHubTokenSourceLabel(ghState.tokenSource);
        ghAccountStatusEl.innerHTML = `<span class="mdv-gh-account-dot"></span><span>Conectado como <strong>${escapeHtmlText(loginTxt)}${escapeHtmlText(nameTxt)}</strong> · ${escapeHtmlText(srcTxt)}</span>`;
        ghAccountStatusEl.hidden = false;
      } else {
        ghAccountStatusEl.hidden = true;
      }
    }

    if (ghUserBadgeEl) {
      const badge = ghState.viewer?.login ? `@${ghState.viewer.login}` : '';
      ghUserBadgeEl.textContent = badge;
      ghUserBadgeEl.title = badge
        ? `${badge} · ${formatGitHubTokenSourceLabel(ghState.tokenSource)}`
        : 'Usuario de GitHub conectado';
      ghUserBadgeEl.hidden = !badge;
    }
  }

  function getMergedAllGitHubBranches() {
    const byKey = new Map();
    for (const br of ghState.branches) {
      if (br?.itemKey) byKey.set(br.itemKey, br);
    }
    for (const [k, br] of ghState.pinnedBranches.entries()) {
      if (!byKey.has(k)) byKey.set(k, br);
    }
    return Array.from(byKey.values());
  }

  function findGitHubBranchByKey(itemKey) {
    if (!itemKey) return null;
    return (
      ghState.branches.find((b) => b.itemKey === itemKey) ||
      ghState.pinnedBranches.get(itemKey) ||
      null
    );
  }

  function projectHasNonDefaultBranch(repoFullName) {
    if (!repoFullName) return false;
    const pMeta = Array.isArray(ghState.projects)
      ? ghState.projects.find((p) => p.fullName === repoFullName)
      : null;
    if (pMeta && typeof pMeta.openBranchCount === 'number') {
      return pMeta.openBranchCount > 0;
    }
    return getMergedAllGitHubBranches().some(
      (x) => x.repoFullName === repoFullName && !x.isDefault
    );
  }

  function branchMatchesGitHubPrFilter(br, filterMode = ghState.prFilter) {
    if (githubItemHasOpenTerminal(br.itemKey)) return true;
    if (filterMode === 'all') return true;
    if (br.isDefault) {
      if (filterMode === 'active' && !projectHasNonDefaultBranch(br.repoFullName)) {
        if (ghState.projectFilter && ghState.projectFilter === br.repoFullName) {
          return true;
        }
        const q = (ghSearchInput?.value || '').trim().toLowerCase();
        if (
          q.length >= 2 &&
          (String(br.repo || '').toLowerCase().includes(q) ||
            String(br.repoFullName || '').toLowerCase().includes(q))
        ) {
          return true;
        }
      }
      return false;
    }
    if (filterMode === 'with_pr') {
      return Boolean(br.pr && br.pr.state === 'OPEN');
    }
    if (filterMode === 'without_pr') {
      return !br.pr;
    }
    return true; // 'active': all non-default open branches
  }

  function getGitHubPrFilteredBranches() {
    return getMergedAllGitHubBranches().filter((b) =>
      branchMatchesGitHubPrFilter(b, ghState.prFilter)
    );
  }

  function getGitHubProjectScopedBranches() {
    const pf = ghState.projectFilter || 'all';
    return getGitHubPrFilteredBranches().filter(
      (b) => githubItemHasOpenTerminal(b.itemKey) || pf === 'all' || b.repoFullName === pf
    );
  }

  function buildGitHubAuthorSubTabs() {
    const scoped = getGitHubProjectScopedBranches();
    let mineCount = 0;
    const teammatesMap = new Map(); // authorKey -> { key, login, name, initials, count }

    for (const b of scoped) {
      if (b.isMine) {
        mineCount++;
        continue;
      }
      const key = b.authorKey || '__unknown__';
      const existing = teammatesMap.get(key);
      if (existing) {
        existing.count++;
      } else {
        teammatesMap.set(key, {
          key,
          login: b.authorLogin || '',
          name: b.authorName || 'Sin autor',
          initials: b.authorInitials || '?',
          count: 1
        });
      }
    }

    const entries = Array.from(teammatesMap.values());
    entries.sort((a, b) => {
      if ((a.key === '__unknown__') !== (b.key === '__unknown__')) {
        return a.key === '__unknown__' ? 1 : -1;
      }
      return a.name.localeCompare(b.name, 'es', { sensitivity: 'base' });
    });

    const firstNamesCount = new Map();
    for (const e of entries) {
      const fn = e.name.split(/\s+/)[0].toLowerCase();
      firstNamesCount.set(fn, (firstNamesCount.get(fn) || 0) + 1);
    }
    for (const e of entries) {
      if (e.key === '__unknown__') {
        e.shortName = 'Sin autor';
        continue;
      }
      const parts = e.name.split(/\s+/).filter(Boolean);
      const fn = parts[0] || e.name;
      if ((firstNamesCount.get(fn.toLowerCase()) || 0) > 1 && parts.length > 1) {
        e.shortName = `${fn} ${parts[1][0].toUpperCase()}.`;
      } else {
        e.shortName = fn;
      }
    }

    const viewerTitle = ghState.viewer?.login
      ? `Tus ramas propias (@${ghState.viewer.login})`
      : 'Tus ramas propias';
    const tabs = [
      {
        id: 'team',
        label: 'Equipo',
        title: 'Todas las ramas abiertas del equipo',
        count: scoped.length
      },
      {
        id: 'mine',
        label: 'Mías',
        title: viewerTitle,
        count: mineCount
      }
    ];
    for (const e of entries) {
      const fullTitle = e.login ? `${e.name} (@${e.login})` : e.name;
      tabs.push({
        id: e.key,
        label: e.shortName,
        title: fullTitle,
        count: e.count
      });
    }
    return tabs;
  }

  function renderGitHubAuthorTabs() {
    if (!ghAuthorTabsEl) return;
    const scoped = getGitHubProjectScopedBranches();
    const tabs = buildGitHubAuthorSubTabs();
    if (!tabs.some((t) => t.id === ghState.authorFilter)) {
      ghState.authorFilter = 'team';
      localStorage.setItem('mdv-gh-author', 'team');
    }
    if (ghAuthorScrollEl) {
      ghAuthorScrollEl.hidden = !ghState.connected || (scoped.length === 0 && ghState.branches.length === 0);
    }
    ghAuthorTabsEl.innerHTML = tabs
      .map((tab) => {
        const isAct = tab.id === ghState.authorFilter;
        return `
          <button type="button" class="mdv-cu-subtab${isAct ? ' is-active' : ''}" role="tab" aria-selected="${isAct ? 'true' : 'false'}" data-gh-author="${escapeHtmlAttr(tab.id)}" title="${escapeHtmlAttr(tab.title)}">
            <span>${escapeHtmlText(tab.label)}</span>
            <span class="mdv-cu-subtab-count">${tab.count}</span>
          </button>`;
      })
      .join('');
    ghAuthorOs?.update?.(true);
  }

  function cycleGitHubAuthorTab(delta) {
    const tabs = buildGitHubAuthorSubTabs();
    if (tabs.length <= 1) return;
    const curIdx = Math.max(0, tabs.findIndex((t) => t.id === ghState.authorFilter));
    const nextTab = tabs[(curIdx + delta + tabs.length) % tabs.length];
    ghState.authorFilter = nextTab.id;
    localStorage.setItem('mdv-gh-author', nextTab.id);
    ghState.selectedIdx = -1;
    renderGitHubAuthorTabs();
    renderGitHubBranchesList();
    ghAuthorTabsEl
      ?.querySelector('.mdv-cu-subtab.is-active')
      ?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }

  function syncGitHubProjectSelectOptions() {
    if (!ghProjectSelect) return;
    const projects = Array.isArray(ghState.projects) ? ghState.projects : [];
    const distinctOwners = new Set(projects.map((p) => (p.owner || '').toLowerCase())).size;
    const validValues = new Set(['all', ...projects.map((p) => p.fullName)]);
    if (!validValues.has(ghState.projectFilter)) {
      ghState.projectFilter = 'all';
      localStorage.setItem('mdv-gh-project', 'all');
    }

    const optionsHtml = [
      `<option value="all"${ghState.projectFilter === 'all' ? ' selected' : ''}>Todos los proyectos (${projects.length})</option>`,
      ...projects.map((p) => {
        const baseLabel = distinctOwners > 1 ? p.fullName : p.name;
        const countSuffix = p.openBranchCount > 0 ? ` (${p.openBranchCount})` : '';
        const label = `${baseLabel}${countSuffix}`;
        const sel = p.fullName === ghState.projectFilter ? ' selected' : '';
        return `<option value="${escapeHtmlAttr(p.fullName)}"${sel}>${escapeHtmlText(label)}</option>`;
      })
    ].join('');

    if (ghProjectSelect.innerHTML !== optionsHtml) {
      ghProjectSelect.innerHTML = optionsHtml;
    }
    ghProjectSelect.value = ghState.projectFilter;
    ghProjectCombobox?.syncFromSelect();
  }

  function getFilteredGitHubBranches() {
    const af = ghState.authorFilter || 'team';
    const q = (ghSearchInput?.value || '').trim().toLowerCase();
    const scoped = getGitHubProjectScopedBranches();

    return scoped.filter((b) => {
      if (!githubItemHasOpenTerminal(b.itemKey)) {
        if (af === 'mine' && !b.isMine) return false;
        if (af !== 'team' && af !== 'mine' && b.authorKey !== af) return false;
      }
      if (!q) return true;
      const prTxt = b.pr
        ? `#${b.pr.number} ${b.pr.title || ''} ${b.pr.statusLabel || ''}`
        : 'sin pr';
      const hay = [
        b.name || '',
        b.repo || '',
        b.repoFullName || '',
        b.authorName || '',
        b.authorLogin || '',
        b.commitMessage || '',
        b.commitOid || '',
        ...(Array.isArray(b.taskCodes) ? b.taskCodes : []),
        prTxt
      ]
        .join(' ')
        .toLowerCase();
      return hay.includes(q);
    });
  }

  const OPEN_GH_TERMS_GROUP_KEY = '__gh_open_terms__';

  function getGitHubBranchRenderGroupKey(br) {
    if (githubItemHasOpenTerminal(br.itemKey)) return OPEN_GH_TERMS_GROUP_KEY;
    return `project:${br.repoFullName}`;
  }

  function persistCollapsedGitHubGroups() {
    try {
      localStorage.setItem(
        'mdv-gh-collapsed-groups',
        JSON.stringify(Array.from(ghState.collapsedGroups))
      );
    } catch {}
  }

  function toggleGitHubGroupCollapsed(groupKey) {
    if (!groupKey) return false;
    const prevSelectedKey =
      ghListEl?.querySelector('.mdv-gh-item.is-selected')?.getAttribute('data-gh-item-key') || null;
    let nowCollapsed = false;
    if (ghState.collapsedGroups.has(groupKey)) {
      ghState.collapsedGroups.delete(groupKey);
    } else {
      ghState.collapsedGroups.add(groupKey);
      nowCollapsed = true;
    }
    persistCollapsedGitHubGroups();
    if (prevSelectedKey) {
      const nextVisible = getFilteredGitHubBranches().filter(
        (b) => !ghState.collapsedGroups.has(getGitHubBranchRenderGroupKey(b))
      );
      ghState.selectedIdx = nextVisible.findIndex((b) => b.itemKey === prevSelectedKey);
    } else {
      ghState.selectedIdx = -1;
    }
    renderGitHubBranchesList();
    return nowCollapsed;
  }

  function renderGitHubPrPillHtml(pr) {
    if (!pr) return '';
    const sKey = escapeHtmlText(pr.statusKey || 'open');
    const sLabel = escapeHtmlText(pr.statusLabel || 'PR');
    const filesNum = Number(pr.changedFiles || 0);
    const filesTxt = `${filesNum} ${filesNum === 1 ? 'archivo' : 'archivos'}`;
    const addNum = Number(pr.additions || 0);
    const delNum = Number(pr.deletions || 0);
    let ciHtml = '';
    if (pr.ciState === 'SUCCESS') {
      ciHtml = `<span class="mdv-cu-pr-ci is-ok" title="Checks en verde (SUCCESS)">✓</span>`;
    } else if (pr.ciState === 'FAILURE' || pr.ciState === 'ERROR') {
      ciHtml = `<span class="mdv-cu-pr-ci is-fail" title="Checks fallando (${escapeHtmlText(pr.ciState)})">✕</span>`;
    } else if (pr.ciState === 'PENDING' || pr.ciState === 'EXPECTED') {
      ciHtml = `<span class="mdv-cu-pr-ci is-pending" title="Checks en ejecución">●</span>`;
    }
    const tip = `PR #${pr.number} — ${pr.title || sLabel}`;
    return `
      <div class="mdv-gh-pr-box">
        <div class="mdv-cu-pr-row">
          <button type="button" class="mdv-cu-pr-pill is-pr-${sKey}" data-gh-open-url="${escapeHtmlAttr(pr.url)}" title="${escapeHtmlAttr(tip)}">
            <svg viewBox="0 0 16 16" width="11" height="11" fill="currentColor" aria-hidden="true"><path d="M1.5 3.25a2.25 2.25 0 1 1 3 2.122v5.256a2.251 2.251 0 1 1-1.5 0V5.372A2.25 2.25 0 0 1 1.5 3.25Zm5.677-.177L9.573.677A.25.25 0 0 1 10 .854V2.5h1A2.5 2.5 0 0 1 13.5 5v5.628a2.251 2.251 0 1 1-1.5 0V5a1 1 0 0 0-1-1h-1v1.646a.25.25 0 0 1-.427.177L7.177 3.427a.25.25 0 0 1 0-.354ZM3.75 2.5a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Zm0 9.5a.75.75 0 1 0 0 1.5.75.75 0 0 0 0-1.5Zm8.25.75a.75.75 0 1 0 1.5 0 .75.75 0 0 0-1.5 0Z"/></svg>
            <span class="mdv-cu-pr-repo">#${pr.number}</span>
            <span class="mdv-cu-pr-sep">·</span>
            <span class="mdv-cu-pr-state">${sLabel}</span>
            ${ciHtml}
          </button>
          <span class="mdv-cu-pr-stats" title="${filesNum} archivos modificados (+${addNum} / -${delNum} líneas)">
            <span class="mdv-cu-pr-files">${filesTxt}</span>
            <span class="mdv-cu-pr-add">+${addNum}</span>
            <span class="mdv-cu-pr-del">−${delNum}</span>
          </span>
        </div>
        ${pr.title ? `<div class="mdv-gh-pr-title">${escapeHtmlText(pr.title)}</div>` : ''}
      </div>`;
  }

  function renderGitHubBranchesList() {
    if (ghSearchClearBtn) {
      ghSearchClearBtn.hidden = !Boolean(ghSearchInput?.value?.length);
    }
    if (!ghListEl) return;
    syncGitHubProjectSelectOptions();
    if (ghPrFilterSelect) ghPrFilterSelect.value = ghState.prFilter || 'active';
    ghPrFilterCombobox?.syncFromSelect();
    renderGitHubAuthorTabs();

    const activeOpenTotal = ghState.branches.filter((b) => !b.isDefault).length;
    if (ghCountChipEl) {
      ghCountChipEl.textContent = String(activeOpenTotal);
      ghCountChipEl.hidden = !ghState.connected;
    }

    // Order so open terminals appear pinned at top, preserving project grouping beneath
    const rawFiltered = getFilteredGitHubBranches();
    const filtered = [...rawFiltered].sort((a, b) => {
      const ta = githubItemHasOpenTerminal(a.itemKey);
      const tb = githubItemHasOpenTerminal(b.itemKey);
      if (ta !== tb) return ta ? -1 : 1;
      return 0;
    });

    if (ghEmptyEl) {
      ghEmptyEl.hidden = ghState.loading || filtered.length > 0;
    }

    const projectMetaByFull = new Map(
      (ghState.projects || []).map((p) => [p.fullName, p])
    );
    const distinctOwners = new Set(
      (ghState.projects || []).map((p) => (p.owner || '').toLowerCase())
    ).size;

    const groupCounts = new Map();
    let visibleCount = 0;
    for (const br of filtered) {
      const gk = getGitHubBranchRenderGroupKey(br);
      groupCounts.set(gk, (groupCounts.get(gk) || 0) + 1);
      if (!ghState.collapsedGroups.has(gk)) {
        visibleCount++;
      }
    }

    if (ghState.selectedIdx >= visibleCount) {
      ghState.selectedIdx = visibleCount - 1;
    }

    let lastGroupKey = null;
    let visibleIdx = 0;
    const focusedTaskId = getActiveTerminalTaskId();
    const zoneIsTerm = focusZone === 'terminal';
    const htmlParts = [];
    const chevronSvg = `<svg class="mdv-cu-group-chevron" viewBox="0 0 12 12" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 4.25 6 7.75l3.5-3.5"/></svg>`;
    const repoSvg = `<svg class="mdv-gh-repo-group-icon" viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true"><path d="M2 2.5A2.5 2.5 0 0 1 4.5 0h8.75a.75.75 0 0 1 .75.75v12.5a.75.75 0 0 1-.75.75h-2.5a.75.75 0 0 1 0-1.5h1.75v-2h-8a1 1 0 0 0-.714 1.7.75.75 0 1 1-1.072 1.05A2.495 2.495 0 0 1 2 11.5Zm10.5-1h-8a1 1 0 0 0-1 1v6.708A2.486 2.486 0 0 1 4.5 9h8ZM5 12.25a.25.25 0 0 1 .25-.25h3.5a.25.25 0 0 1 .25.25v3.25a.25.25 0 0 1-.4.2l-1.45-1.087a.249.249 0 0 0-.3 0L5.4 15.7a.25.25 0 0 1-.4-.2Z"/></svg>`;

    filtered.forEach((br) => {
      const gKey = getGitHubBranchRenderGroupKey(br);
      const isCollapsed = ghState.collapsedGroups.has(gKey);
      if (gKey !== lastGroupKey) {
        lastGroupKey = gKey;
        const collapsedCls = isCollapsed ? ' is-collapsed' : '';
        const toggleTitle = isCollapsed
          ? 'Clic para mostrar ramas del proyecto'
          : 'Clic para colapsar ramas del proyecto';
        const commonAttrs = `data-gh-toggle-group="${escapeHtmlAttr(gKey)}" role="button" tabindex="0" aria-expanded="${isCollapsed ? 'false' : 'true'}" title="${toggleTitle}"`;

        if (gKey === OPEN_GH_TERMS_GROUP_KEY) {
          htmlParts.push(`
          <li class="mdv-cu-status-group is-open-terms-group${collapsedCls}" ${commonAttrs}>
            ${chevronSvg}
            <span class="mdv-cu-term-group-glyph">&gt;_</span>
            <span class="mdv-cu-status-group-label">Terminales abiertas</span>
            <span class="mdv-cu-status-group-count">${groupCounts.get(gKey) || 0}</span>
          </li>`);
        } else {
          const pMeta = projectMetaByFull.get(br.repoFullName);
          const groupTitle = distinctOwners > 1 ? br.repoFullName : br.repo;
          const localPill = pMeta?.isLocalWorkspace
            ? `<span class="mdv-gh-repo-local-pill" title="Clonado localmente en tu workspace (${escapeHtmlAttr(pMeta.localPath || '')})">Local</span>`
            : '';
          htmlParts.push(`
          <li class="mdv-cu-status-group is-gh-project-group${collapsedCls}" ${commonAttrs}>
            ${chevronSvg}
            ${repoSvg}
            <span class="mdv-cu-status-group-label">${escapeHtmlText(groupTitle)}</span>
            ${localPill}
            <span class="mdv-cu-status-group-count">${groupCounts.get(gKey) || 0}</span>
          </li>`);
        }
      }

      if (isCollapsed) return;
      const cardIdx = visibleIdx++;

      const paneId = taskTerminals.get(br.itemKey);
      const termPane = paneId ? termPanes.get(paneId) : null;
      const hasTerm = Boolean(termPane);
      const spec = getTaskTermVisualSpec(termPane);
      const termCardCls = spec.cardCls ? ` ${spec.cardCls}` : '';
      let termBadgeHtml = `<span class="mdv-cu-term-badge ${spec.badgeCls}" title="Haz clic en la rama para abrir un terminal con Claude">${escapeHtmlText(spec.label)}</span>`;
      if (hasTerm) {
        termBadgeHtml = `
          <span class="mdv-cu-term-badge ${spec.badgeCls}" title="${escapeHtmlAttr(spec.title)}">
            <span class="mdv-cu-term-dot"></span>
            <span>${escapeHtmlText(spec.label)}</span>
          </span>
          <button type="button" class="mdv-cu-term-kill" data-gh-kill-term="${escapeHtmlAttr(br.itemKey)}" title="Cerrar y terminar proceso del terminal">✕</button>`;
      }

      const primaryUrl = br.pr?.url || br.branchUrl || br.repoUrl;
      const openBtnTitle = br.pr
        ? `Abrir PR #${br.pr.number} en GitHub`
        : 'Abrir rama en GitHub';

      const flagsHtml = [
        br.isDefault ? `<span class="mdv-gh-flag-pill">default</span>` : '',
        !br.isRemote && br.isLocal
          ? `<span class="mdv-gh-flag-pill is-local" title="Rama local aún no subida a origin">Solo local</span>`
          : '',
        br.localWorktreePath
          ? `<span class="mdv-gh-flag-pill is-wt" title="Checked out localmente en: ${escapeHtmlAttr(br.localWorktreePath)}">Worktree</span>`
          : ''
      ]
        .filter(Boolean)
        .join('');

      const taskCodesHtml = (Array.isArray(br.taskCodes) ? br.taskCodes : [])
        .slice(0, 2)
        .map(
          (code) =>
            `<button type="button" class="mdv-cu-task-id" data-gh-copy-text="${escapeHtmlAttr(code)}" title="Código de tarea detectado — clic para copiar">${escapeHtmlText(code)}</button>`
        )
        .join('');

      let prBodyHtml = '';
      if (br.pr) {
        prBodyHtml = renderGitHubPrPillHtml(br.pr);
      } else {
        const createPrBtn =
          br.isRemote && !br.isDefault && br.createPrUrl
            ? `<button type="button" class="mdv-pane-btn mdv-gh-create-pr-btn" data-gh-open-url="${escapeHtmlAttr(br.createPrUrl)}" title="Abrir comparación en GitHub para crear Pull Request">+ Crear PR ↗</button>`
            : '';
        prBodyHtml = `
          <div class="mdv-gh-no-pr-row">
            <span class="mdv-gh-no-pr-pill">○ Sin PR</span>
            ${createPrBtn}
          </div>
          ${br.commitMessage ? `<div class="mdv-gh-commit-msg">${escapeHtmlText(br.commitMessage)}</div>` : ''}`;
      }

      const shortSha = br.commitOid ? br.commitOid.slice(0, 7) : '';
      const updatedRel = formatRelativeUpdated(br.pr?.updatedAt || br.committedDate);
      const isSel = cardIdx === ghState.selectedIdx;
      const isTermFocused = Boolean(focusedTaskId && br.itemKey === focusedTaskId);
      const focusCardCls = isTermFocused
        ? ` is-term-focused${zoneIsTerm ? ' is-term-zone-live' : ''}`
        : '';

      htmlParts.push(`
        <li class="mdv-cu-task-item mdv-gh-item${isSel ? ' is-selected' : ''}${termCardCls}${focusCardCls}" data-gh-idx="${cardIdx}" data-gh-item-key="${escapeHtmlAttr(br.itemKey)}" data-cu-has-term="${hasTerm ? '1' : '0'}" data-gh-url="${escapeHtmlAttr(primaryUrl)}">
          <div class="mdv-cu-task-top">
            <button type="button" class="mdv-gh-branch-pill" data-gh-copy-text="${escapeHtmlAttr(br.name)}" title="Clic para copiar nombre de rama: ${escapeHtmlAttr(br.name)}">
              <span>⎇</span>
              <span class="mdv-gh-branch-name">${escapeHtmlText(br.name)}</span>
            </button>
            ${flagsHtml}
            ${taskCodesHtml}
            <span class="mdv-cu-focus-pill" data-cu-focus-pill${isTermFocused ? '' : ' hidden'} title="El terminal de esta rama está actualmente en foco">◉ En foco</span>
            <div class="mdv-cu-term-wrap">
              ${termBadgeHtml}
              <button type="button" class="mdv-pane-btn mdv-cu-open-btn" data-gh-open-url="${escapeHtmlAttr(primaryUrl)}" title="${escapeHtmlAttr(openBtnTitle)}">↗</button>
            </div>
          </div>
          ${prBodyHtml}
          <div class="mdv-cu-task-meta">
            <span class="mdv-cu-list-crumb" title="${escapeHtmlAttr(br.repoFullName)}">${escapeHtmlText(br.repo)}</span>
            ${shortSha ? `<span class="mdv-gh-sha">${escapeHtmlText(shortSha)}</span>` : ''}
            ${updatedRel ? `<span>${escapeHtmlText(updatedRel)}</span>` : ''}
            <span class="mdv-gh-author-chip" title="${escapeHtmlAttr(br.authorLogin ? `${br.authorName} (@${br.authorLogin})` : br.authorName)}">
              <span class="mdv-cu-avatar">${escapeHtmlText(br.authorInitials || '?')}</span>
              <span class="mdv-gh-author-name">${escapeHtmlText(br.authorName)}</span>
            </span>
          </div>
        </li>`);
    });

    ghListEl.innerHTML = htmlParts.join('');
  }

  async function loadGitHubOverview({ refresh = false, silent = false } = {}) {
    if (ghState.loading) return;
    ghState.loading = true;
    if (!silent && ghErrorEl) ghErrorEl.hidden = true;

    const prevSelectedKey = silent
      ? ghListEl?.querySelector('.mdv-gh-item.is-selected')?.getAttribute('data-gh-item-key') || null
      : null;

    if (!silent && ghState.branches.length === 0) {
      if (ghLoadingEl) ghLoadingEl.hidden = false;
      if (ghEmptyEl) ghEmptyEl.hidden = true;
    }

    let fetchOk = false;
    try {
      const qs = refresh ? '?refresh=true' : '';
      const res = await fetch(`/api/github/overview${qs}`, { cache: 'no-store' });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) {
        if (data.unauthorized || res.status === 401) {
          ghState.connected = false;
          ghState.hasSavedToken = Boolean(data.hasSavedToken);
          ghState.showingSettings = false;
          renderGitHubViewMode();
          if (ghAuthErrorEl && data.error) {
            ghAuthErrorEl.textContent = data.error;
            ghAuthErrorEl.hidden = false;
          }
          return;
        }
        if (!silent && ghErrorEl) {
          ghErrorEl.textContent =
            data.error || 'No se pudieron consultar los repositorios y ramas de GitHub.';
          ghErrorEl.hidden = false;
        }
        return;
      }

      fetchOk = true;
      ghState.lastFetchedAt = Date.now();
      if (ghErrorEl) ghErrorEl.hidden = true;
      ghState.connected = true;
      ghState.hasSavedToken = Boolean(data.hasSavedToken);
      ghState.tokenSource = data.tokenSource || 'auto';
      ghState.viewer = data.viewer || { login: '', name: '' };
      ghState.projects = Array.isArray(data.projects) ? data.projects : [];
      ghState.branches = Array.isArray(data.branches) ? data.branches : [];
      ghState.authors = Array.isArray(data.authors) ? data.authors : [];

      for (const br of ghState.branches) {
        if (br?.itemKey && ghState.pinnedBranches.has(br.itemKey)) {
          ghState.pinnedBranches.set(br.itemKey, br);
        }
      }

      if (silent && prevSelectedKey) {
        const nextVisible = getFilteredGitHubBranches().filter(
          (b) => !ghState.collapsedGroups.has(getGitHubBranchRenderGroupKey(b))
        );
        ghState.selectedIdx = nextVisible.findIndex((b) => b.itemKey === prevSelectedKey);
      }

      // Unified integration: keep ClickUp task PR slots in sync using the freshly warmed backend PR index!
      if (cuState.connected && cuState.loadedOnce && cuState.tasks.length > 0) {
        fetchGitHubPrsForTasks(getActivePipelineTasks(), { refresh: false });
      }
    } catch {
      if (!silent && ghErrorEl) {
        ghErrorEl.textContent = 'Error de conexión al consultar GitHub.';
        ghErrorEl.hidden = false;
      }
    } finally {
      ghState.loading = false;
      if (ghLoadingEl) ghLoadingEl.hidden = true;
      if (!silent || fetchOk) {
        renderGitHubViewMode();
        renderGitHubBranchesList();
      }
    }
  }

  async function ensureGitHubBootstrapped() {
    renderGitHubViewMode();
    if (ghState.loadedOnce) return;
    ghState.loadedOnce = true;

    try {
      const res = await fetch('/api/github/status', { cache: 'no-store' });
      if (res.ok) {
        const st = await res.json();
        ghState.connected = Boolean(st.connected);
        ghState.hasSavedToken = Boolean(st.hasSavedToken);
        ghState.tokenSource = st.tokenSource || '';
        if (st.viewer) ghState.viewer = st.viewer;
      }
    } catch {}

    renderGitHubViewMode();
    if (ghState.connected) {
      await loadGitHubOverview({ refresh: false });
    }
  }

  async function submitGitHubToken() {
    if (ghAuthErrorEl) ghAuthErrorEl.hidden = true;
    const apiToken = (ghTokenInput?.value || '').trim();
    if (!apiToken && !ghState.connected && !ghState.hasSavedToken) {
      if (ghAuthErrorEl) {
        ghAuthErrorEl.textContent =
          'Pega tu Personal Access Token de GitHub (ghp_... o github_pat_...) o ejecuta `gh auth login`.';
        ghAuthErrorEl.hidden = false;
      }
      ghTokenInput?.focus();
      return;
    }

    if (ghConnectBtn) {
      ghConnectBtn.disabled = true;
      ghConnectBtn.textContent = 'Verificando...';
    }
    try {
      const res = await fetch('/api/github/connect', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ apiToken })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) {
        if (ghAuthErrorEl) {
          ghAuthErrorEl.textContent =
            data.error || 'No se pudo validar el token en GitHub.';
          ghAuthErrorEl.hidden = false;
        }
        return;
      }
      ghState.connected = true;
      ghState.hasSavedToken = Boolean(data.hasSavedToken);
      ghState.tokenSource = data.tokenSource || 'saved';
      if (data.viewer) ghState.viewer = data.viewer;
      ghState.showingSettings = false;
      if (ghTokenInput) ghTokenInput.value = '';
      renderGitHubViewMode();
      showToast(
        ghState.viewer?.login
          ? `¡GitHub conectado (@${ghState.viewer.login})!`
          : '¡GitHub conectado!'
      );
      await loadGitHubOverview({ refresh: true });
    } catch {
      if (ghAuthErrorEl) {
        ghAuthErrorEl.textContent = 'Error local al conectar con GitHub.';
        ghAuthErrorEl.hidden = false;
      }
    } finally {
      if (ghConnectBtn) {
        ghConnectBtn.disabled = false;
      }
      renderGitHubViewMode();
    }
  }

  function findExistingPaneForGitHubBranch(itemKey) {
    if (!itemKey) return null;
    const mappedId = taskTerminals.get(itemKey);
    const mapped = mappedId ? termPanes.get(mappedId) : null;
    if (mapped) return mapped;
    for (const p of termPanes.values()) {
      if (p.taskMeta?.id === itemKey) {
        taskTerminals.set(itemKey, p.id);
        return p;
      }
    }
    return null;
  }

  async function toggleGitHubBranchTerminal(branch) {
    if (!branch?.itemKey) return;
    const itemKey = branch.itemKey;
    const existingPane = findExistingPaneForGitHubBranch(itemKey);

    if (!existingPane) {
      const spec = resolveTaskTerminalSpawnSpec();
      const preferredLocalCwd = branch.localWorktreePath || branch.localRepoPath || '';
      const targetCwd = preferredLocalCwd || spec.cwd;
      const codeLabel = `${branch.repo}:${branch.name}`;
      const taskMetaObj = {
        id: itemKey,
        code: codeLabel,
        name: branch.pr ? `PR #${branch.pr.number} · ${branch.pr.title}` : branch.name,
        url: branch.pr?.url || branch.branchUrl || branch.repoUrl || '',
        status: branch.pr?.statusLabel || 'Rama Git',
        statusColor: branch.pr?.state === 'OPEN' ? '#10b981' : '#60a5fa'
      };

      const pristinePane = !preferredLocalCwd
        ? findPristineIdleDefaultPane(spec.wslDistro)
        : null;
      let targetPane = pristinePane;

      if (pristinePane) {
        pristinePane.taskMeta = taskMetaObj;
        const badgeEl = pristinePane.section?.querySelector('[data-pane-task-badge]');
        if (badgeEl) {
          badgeEl.textContent = codeLabel;
          badgeEl.hidden = false;
        }
        applyPaneTaskBadgeColor(pristinePane);
        taskTerminals.set(itemKey, pristinePane.id);
        ghState.pinnedBranches.set(itemKey, branch);
        setFocusZone('terminal', pristinePane.id, false);
        syncTaskCardAfterTermChange(itemKey);
        scheduleSaveWorkspaceState();
      } else {
        targetPane = createTerminalPane({
          cwd: targetCwd,
          explicitCwd: Boolean(preferredLocalCwd),
          wslDistro: spec.wslDistro,
          taskMeta: taskMetaObj
        });
        taskTerminals.set(itemKey, targetPane.id);
        ghState.pinnedBranches.set(itemKey, branch);
        mountAndBootTaskPane(targetPane, '');
        syncTaskCardAfterTermChange(itemKey);
        scheduleSaveWorkspaceState();
      }

      targetPane._preparingContext = true;
      showToast(`Claude · ${codeLabel}`);
      try {
        const prepRes = await fetch('/api/github/prepare-context', {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({
            branch,
            wslDistro: targetPane.wslDistro || '',
            isInstabox: Boolean(targetPane.instabox)
          })
        });
        const prepData = await prepRes.json().catch(() => ({}));
        if (prepRes.ok && prepData?.shellCommand) {
          targetPane.runShellCommand(prepData.shellCommand);
        } else {
          targetPane.runShellCommand('claude');
        }
      } catch {
        targetPane.runShellCommand('claude');
      } finally {
        targetPane._preparingContext = false;
      }
      return;
    }

    if (existingPane._preparingContext) {
      if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
        switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      }
      setFocusZone('terminal', existingPane.id, false);
      return;
    }

    if (existingPane.tabId && existingPane.tabId !== activeWorkspaceTabId) {
      switchWorkspaceTab(existingPane.tabId, { focus: false, announce: false });
      if (existingPane.isHidden) {
        showTerminalPane(existingPane.id);
      } else {
        clearZoomedTerminalPane({ fit: false });
        existingPane.ensureHealthyConnection?.({ afterWake: false });
        setFocusZone('terminal', existingPane.id, false);
        requestAnimationFrame(() => {
          fitAllTerminals(false, { repaint: true });
        });
      }
      return;
    }

    if (existingPane.isHidden) {
      showTerminalPane(existingPane.id);
    } else if (zoomedTermPaneId && zoomedTermPaneId !== existingPane.id) {
      clearZoomedTerminalPane({ fit: false });
      existingPane.ensureHealthyConnection?.({ afterWake: false });
      setFocusZone('terminal', existingPane.id, false);
      requestAnimationFrame(() => {
        fitAllTerminals(false, { repaint: true });
      });
    } else {
      hideTerminalPane(existingPane.id);
    }
  }

  function moveGitHubSelection(delta) {
    if (!ghListEl) return;
    const items = Array.from(ghListEl.querySelectorAll('.mdv-gh-item'));
    if (!items.length) return;
    if (ghState.selectedIdx < 0) {
      ghState.selectedIdx = 0;
    } else {
      ghState.selectedIdx = Math.min(
        items.length - 1,
        Math.max(0, ghState.selectedIdx + delta)
      );
    }
    items.forEach((li, i) => li.classList.toggle('is-selected', i === ghState.selectedIdx));
    items[ghState.selectedIdx]?.scrollIntoView({ block: 'nearest' });
  }

  function toggleSelectedGitHubBranchTerminal() {
    let sel = ghListEl?.querySelector('.mdv-gh-item.is-selected');
    if (!sel) {
      moveGitHubSelection(0);
      sel = ghListEl?.querySelector('.mdv-gh-item.is-selected');
    }
    const key = sel?.getAttribute('data-gh-item-key');
    const br = findGitHubBranchByKey(key);
    if (br) toggleGitHubBranchTerminal(br);
  }

  function openSelectedGitHubBranchExternal() {
    let sel = ghListEl?.querySelector('.mdv-gh-item.is-selected');
    if (!sel) {
      moveGitHubSelection(0);
      sel = ghListEl?.querySelector('.mdv-gh-item.is-selected');
    }
    const url = sel?.getAttribute('data-gh-url');
    if (url) openExternalUrl(url);
  }

  function setGitHubPrFilter(mode, { announce = false } = {}) {
    const valid = ['active', 'with_pr', 'without_pr', 'all'];
    const next = valid.includes(mode) ? mode : 'active';
    ghState.prFilter = next;
    localStorage.setItem('mdv-gh-pr-filter', next);
    if (ghPrFilterSelect) ghPrFilterSelect.value = next;
    ghPrFilterCombobox?.syncFromSelect();
    ghState.selectedIdx = -1;
    renderGitHubBranchesList();
    if (announce) {
      const labels = {
        active: 'Ramas abiertas',
        with_pr: 'Con PR abierto',
        without_pr: 'Sin PR',
        all: 'Todas las ramas (incl. default)'
      };
      showToast(`Filtro GitHub: ${labels[next]}`);
    }
  }

  function cycleGitHubPrFilter() {
    const order = ['active', 'with_pr', 'without_pr', 'all'];
    const idx = Math.max(0, order.indexOf(ghState.prFilter));
    setGitHubPrFilter(order[(idx + 1) % order.length], { announce: true });
  }

  ghOpenTokensBtn?.addEventListener('click', () => {
    openExternalUrl('https://github.com/settings/tokens');
  });

  ghConnectBtn?.addEventListener('click', submitGitHubToken);
  ghTokenInput?.addEventListener('keydown', (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      submitGitHubToken();
    }
  });

  ghSettingsBtn?.addEventListener('click', () => {
    ghState.showingSettings = !ghState.showingSettings;
    renderGitHubViewMode();
  });

  ghBackBtn?.addEventListener('click', () => {
    ghState.showingSettings = false;
    renderGitHubViewMode();
  });

  ghDisconnectBtn?.addEventListener('click', async () => {
    const res = await fetch('/api/github/disconnect', { method: 'POST' }).catch(() => null);
    const data = res ? await res.json().catch(() => ({})) : {};
    ghState.hasSavedToken = false;
    ghState.connected = Boolean(data.connected);
    ghState.tokenSource = data.tokenSource || '';
    ghState.viewer = data.viewer || { login: '', name: '' };
    if (!ghState.connected) {
      ghState.showingSettings = false;
      ghState.projects = [];
      ghState.branches = [];
      if (ghCountChipEl) ghCountChipEl.hidden = true;
    }
    renderGitHubViewMode();
    renderGitHubBranchesList();
    showToast(
      ghState.connected
        ? `Token borrado · Activo vía ${formatGitHubTokenSourceLabel(ghState.tokenSource)}`
        : 'Token de GitHub desconectado'
    );
  });

  ghRefreshBtn?.addEventListener('click', () => {
    if (ghState.connected) {
      ghState.showingSettings = false;
      renderGitHubViewMode();
      loadGitHubOverview({ refresh: true, silent: false });
    } else {
      ensureGitHubBootstrapped();
    }
  });

  ghProjectSelect?.addEventListener('change', () => {
    ghState.projectFilter = ghProjectSelect.value || 'all';
    localStorage.setItem('mdv-gh-project', ghState.projectFilter);
    ghState.selectedIdx = -1;
    renderGitHubAuthorTabs();
    renderGitHubBranchesList();
  });

  ghPrFilterSelect?.addEventListener('change', () => {
    setGitHubPrFilter(ghPrFilterSelect.value, { announce: true });
  });

  ghAuthorTabsEl?.addEventListener('click', (e) => {
    const btn = e.target.closest('[data-gh-author]');
    if (!btn) return;
    const nextAuthor = btn.getAttribute('data-gh-author') || 'team';
    if (ghState.authorFilter === nextAuthor) return;
    ghState.authorFilter = nextAuthor;
    localStorage.setItem('mdv-gh-author', nextAuthor);
    ghState.selectedIdx = -1;
    renderGitHubAuthorTabs();
    renderGitHubBranchesList();
  });

  ghSearchInput?.addEventListener('input', () => {
    ghState.selectedIdx = -1;
    if (ghSearchClearBtn) {
      ghSearchClearBtn.hidden = !Boolean(ghSearchInput.value.length);
    }
    renderGitHubBranchesList();
  });

  ghSearchClearBtn?.addEventListener('mousedown', (e) => e.preventDefault());
  ghSearchClearBtn?.addEventListener('click', (e) => {
    e.preventDefault();
    if (ghSearchInput) {
      ghSearchInput.value = '';
      ghSearchInput.focus();
    }
    if (ghSearchClearBtn) ghSearchClearBtn.hidden = true;
    ghState.selectedIdx = -1;
    renderGitHubBranchesList();
  });

  ghListEl?.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    const groupHeader = e.target.closest('[data-gh-toggle-group]');
    if (!groupHeader) return;
    e.preventDefault();
    e.stopPropagation();
    toggleGitHubGroupCollapsed(groupHeader.getAttribute('data-gh-toggle-group'));
  });

  ghListEl?.addEventListener('click', async (e) => {
    const groupHeader = e.target.closest('[data-gh-toggle-group]');
    if (groupHeader) {
      e.preventDefault();
      e.stopPropagation();
      toggleGitHubGroupCollapsed(groupHeader.getAttribute('data-gh-toggle-group'));
      return;
    }
    const killBtn = e.target.closest('[data-gh-kill-term]');
    if (killBtn) {
      e.stopPropagation();
      const key = killBtn.getAttribute('data-gh-kill-term');
      const pid = key ? taskTerminals.get(key) : null;
      if (pid) closeTerminalPane(pid);
      return;
    }
    const copyBtn = e.target.closest('[data-gh-copy-text]');
    if (copyBtn) {
      e.stopPropagation();
      const txt = copyBtn.getAttribute('data-gh-copy-text') || '';
      if (txt) {
        await navigator.clipboard.writeText(txt);
        showToast(`Copiado: ${txt}`);
      }
      return;
    }
    const openBtn = e.target.closest('[data-gh-open-url]');
    if (openBtn) {
      e.stopPropagation();
      const url = openBtn.getAttribute('data-gh-open-url');
      if (url) openExternalUrl(url);
      return;
    }
    const cardEl = e.target.closest('.mdv-gh-item[data-gh-item-key]');
    if (cardEl) {
      const idx = Number(cardEl.getAttribute('data-gh-idx') ?? -1);
      if (idx >= 0) ghState.selectedIdx = idx;
      const key = cardEl.getAttribute('data-gh-item-key');
      const br = findGitHubBranchByKey(key);
      if (br) toggleGitHubBranchTerminal(br);
    }
  });

  const GITHUB_LIVE_RELOAD_MS = 180000;
  setInterval(() => {
    if (!ghState.connected || !ghState.loadedOnce || ghState.loading) return;
    if (document.visibilityState === 'hidden') return;
    if (activeSideTab !== 'github' || document.body.classList.contains('hide-side-zone')) return;
    loadGitHubOverview({ refresh: false, silent: true });
  }, GITHUB_LIVE_RELOAD_MS);

  // =========================================================================
  // IN-APP AUTO-UPDATER (PERIODIC RELEASE CHECK + 1-CLICK INSTALL & HOT RESTART)
  // =========================================================================
  const UPDATE_POLL_INTERVAL_MS = 30 * 60 * 1000; // Check every 30 minutes
  const UPDATE_VISIBILITY_MIN_GAP_MS = 15 * 60 * 1000;
  let latestUpdateInfo = null;
  let lastUpdateCheckAt = 0;
  let isCheckingUpdate = false;
  let isInstallingUpdate = false;

  function getDismissedUpdateVersion() {
    try {
      return sessionStorage.getItem('mdv-dismissed-update-ver') || '';
    } catch {
      return '';
    }
  }

  function dismissUpdateNotice(ver) {
    if (!ver) return;
    try {
      sessionStorage.setItem('mdv-dismissed-update-ver', String(ver));
    } catch {}
  }

  function applyUpdateBadgeUi(info) {
    const hasUpd = Boolean(info?.updateAvailable && info?.latestVersion);
    if (settingsUpdateDotEl) {
      settingsUpdateDotEl.hidden = !hasUpd;
    }
    btnCheckUpdates?.classList.toggle('has-update', hasUpd);
    if (hasUpd) {
      if (checkUpdatesLabelEl) {
        checkUpdatesLabelEl.textContent = `Actualizar a v${info.latestVersion}`;
      }
      if (appVersionPillEl) {
        appVersionPillEl.textContent = 'Nuevo';
      }
    } else {
      if (checkUpdatesLabelEl) {
        checkUpdatesLabelEl.textContent = 'Buscar actualizaciones';
      }
      if (appVersionPillEl) {
        appVersionPillEl.textContent = `v${info?.currentVersion || initCfg.appVersion || '2.2.0'}`;
      }
    }
  }

  function formatReleasePublishedDate(isoStr) {
    if (!isoStr) return '';
    const dt = new Date(isoStr);
    if (Number.isNaN(dt.getTime())) return '';
    try {
      return dt.toLocaleDateString('es-ES', {
        day: 'numeric',
        month: 'short',
        year: 'numeric'
      });
    } catch {
      return '';
    }
  }

  function buildReleaseNotesHtml(info) {
    const serverHtml = String(info?.releaseNotesHtml || '').trim();
    if (serverHtml) {
      return serverHtml;
    }
    const raw = String(info?.releaseNotes || '').trim();
    if (!raw) {
      return `<p class="mdv-update-notes-empty">Incluye mejoras de rendimiento, estabilidad y correcciones publicadas en esta versión. Puedes consultar el detalle completo en GitHub Releases.</p>`;
    }
    return `<p>${escapeHtmlText(raw).replace(/\n{2,}/g, '</p><p>').replace(/\n/g, '<br>')}</p>`;
  }

  function openUpdateModal(info) {
    if (!modalEl || !modalBodyEl || !info?.latestVersion) return;
    if (isInstallingUpdate) return;

    const curVer = info.currentVersion || initCfg.appVersion || '';
    const nextVer = info.latestVersion;
    const rawTitle = String(info.releaseName || '').trim();
    const displayTitle =
      !rawTitle || /^v?\d+\.\d+/i.test(rawTitle)
        ? rawTitle.toLowerCase().startsWith('mdv')
          ? rawTitle
          : `mdv v${nextVer}`
        : rawTitle;
    const notesHtml = buildReleaseNotesHtml(info);
    const pubDate = formatReleasePublishedDate(info.publishedAt);
    const relUrl = info.releaseUrl || 'https://github.com/dmolinae/mdv/releases/latest';

    modalBodyEl.innerHTML = `
      <div class="mdv-update-dialog" data-update-dialog>
        <div class="mdv-update-head">
          <div class="mdv-update-title-wrap">
            <span class="mdv-update-badge">Actualización disponible</span>
            <h3 class="mdv-update-title">${escapeHtmlText(displayTitle)}</h3>
            <p class="mdv-update-sub">Se descargará e instalará automáticamente conservando tus terminales activas y tu espacio de trabajo.</p>
          </div>
          <span class="mdv-update-ver-pill">v${escapeHtmlText(curVer)} → <strong>v${escapeHtmlText(nextVer)}</strong></span>
        </div>

        <div class="mdv-update-notes-card">
          <div class="mdv-update-notes-bar">
            <span>Notas de la versión</span>
            ${pubDate ? `<span class="mdv-update-pub-date">${escapeHtmlText(pubDate)}</span>` : ''}
          </div>
          <div class="mdv-update-notes" data-update-notes>${notesHtml}</div>
        </div>

        <div id="mdv-update-status" class="mdv-update-status" hidden>
          <span id="mdv-update-spinner" class="mdv-update-spinner"></span>
          <span id="mdv-update-status-text">Preparando actualización...</span>
        </div>

        <div class="mdv-update-actions">
          <button type="button" class="mdv-update-link" data-update-open-notes="${escapeHtmlAttr(relUrl)}">Ver release completo en GitHub ↗</button>
          <div class="mdv-update-btn-row">
            <button type="button" id="mdv-update-later-btn" class="mdv-update-secondary-btn">Más tarde</button>
            <button type="button" id="mdv-update-now-btn" class="mdv-update-primary-btn">Actualizar a v${escapeHtmlText(nextVer)}</button>
          </div>
        </div>
      </div>`;

    const notesEl = modalBodyEl.querySelector('[data-update-notes]');
    if (notesEl) {
      initHorizontalBlockScrollbars(notesEl);
      notesEl.addEventListener('click', (ev) => {
        const anchor = ev.target.closest('a[href]');
        if (!anchor) return;
        const href = anchor.getAttribute('href') || '';
        if (/^https?:\/\//i.test(href)) {
          ev.preventDefault();
          ev.stopPropagation();
          openExternalUrl(href);
        } else if (href.startsWith('#')) {
          ev.preventDefault();
        }
      });
    }

    const laterBtn = modalBodyEl.querySelector('#mdv-update-later-btn');
    const nowBtn = modalBodyEl.querySelector('#mdv-update-now-btn');
    const openNotesBtn = modalBodyEl.querySelector('[data-update-open-notes]');

    openNotesBtn?.addEventListener('click', () => {
      openExternalUrl(relUrl);
    });

    laterBtn?.addEventListener('click', () => {
      if (isInstallingUpdate) return;
      dismissUpdateNotice(nextVer);
      modalEl.hidden = true;
      if (focusZone === 'terminal') {
        activeTermPane()?.term?.focus?.();
      }
    });

    nowBtn?.addEventListener('click', () => {
      performInAppUpdate(info);
    });

    if (document.activeElement?.closest('.xterm')) {
      document.activeElement.blur();
    }
    modalEl.hidden = false;
    requestAnimationFrame(() => nowBtn?.focus?.());
  }

  async function performInAppUpdate(info) {
    if (isInstallingUpdate || !info) return;
    isInstallingUpdate = true;

    const laterBtn = modalBodyEl?.querySelector('#mdv-update-later-btn');
    const nowBtn = modalBodyEl?.querySelector('#mdv-update-now-btn');
    const statusBox = modalBodyEl?.querySelector('#mdv-update-status');
    const spinnerEl = modalBodyEl?.querySelector('#mdv-update-spinner');
    const statusTextEl = modalBodyEl?.querySelector('#mdv-update-status-text');

    if (laterBtn) laterBtn.disabled = true;
    if (nowBtn) {
      nowBtn.disabled = true;
      nowBtn.textContent = 'Actualizando...';
    }
    if (statusBox) {
      statusBox.hidden = false;
      statusBox.classList.remove('is-error');
    }
    if (spinnerEl) spinnerEl.hidden = false;
    if (statusTextEl) {
      statusTextEl.textContent = `Descargando e instalando mdv v${info.latestVersion}...`;
    }

    let previousPid = null;
    try {
      const hRes = await fetch(`/api/health?_t=${Date.now()}`, { cache: 'no-store' });
      if (hRes.ok) {
        const hJson = await hRes.json();
        previousPid = hJson.pid ?? null;
      }
    } catch {}

    try {
      // Capture any still-unresolved Claude session IDs right before persisting & restarting
      const pendingSidLookups = [];
      for (const p of termPanes.values()) {
        if (
          (p.claudeActive || p.claudeState !== 'none') &&
          !p.resumedClaudeSessionId &&
          !p.dedicatedInstabox
        ) {
          pendingSidLookups.push(resolveClaudeSessionIdForPane(p));
        }
      }
      if (pendingSidLookups.length > 0) {
        await Promise.race([
          Promise.allSettled(pendingSidLookups),
          new Promise((r) => setTimeout(r, 900))
        ]);
      }
    } catch {}

    try {
      // Persist current terminal split layout right before restarting server
      clearTimeout(saveWsTimer);
      await fetch('/api/workspace-state', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify(buildWorkspaceStateSnapshot())
      });
      workspaceStateFrozenForRestart = true;
    } catch {}

    let updateBinaryInstalled = false;
    try {
      const res = await fetch('/api/update/install', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ tagName: info.tagName || `v${info.latestVersion}` })
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok) {
        throw new Error(data.error || 'No se pudo completar la descarga de la actualización.');
      }

      if (data.alreadyUpToDate) {
        isInstallingUpdate = false;
        workspaceStateFrozenForRestart = false;
        modalEl.hidden = true;
        showToast(`✓ Ya estás en mdv v${data.newVersion}`);
        return;
      }
      updateBinaryInstalled = true;

      if (statusTextEl) {
        statusTextEl.textContent = `✓ Binario v${data.newVersion || info.latestVersion} instalado — Reiniciando servidor...`;
      }

      if (data.reopenWindow) {
        if (statusTextEl) {
          statusTextEl.textContent = `✓ Instalando mdv v${data.newVersion || info.latestVersion} y reabriendo ventana...`;
        }
        return;
      }

      // Poll /api/health until the restarted server responds with the new PID / new version.
      // Never blindly call `window.location.reload()` while the port is unreachable (avoids WebView2 ERR_CONNECTION_REFUSED!).
      const targetVer = data.newVersion || info.latestVersion;
      const deadline = Date.now() + 25000;
      let sawServerDownOrChanged = false;

      const probeNewServerHealthy = async () => {
        const ctrl = typeof AbortController !== 'undefined' ? new AbortController() : null;
        const tId = ctrl ? setTimeout(() => ctrl.abort(), 1200) : 0;
        try {
          const check = await fetch(`/api/health?_t=${Date.now()}`, {
            cache: 'no-store',
            signal: ctrl ? ctrl.signal : undefined
          });
          if (!check.ok) {
            sawServerDownOrChanged = true;
            return null;
          }
          const h = await check.json();
          const pidChanged = previousPid !== null && h.pid && h.pid !== previousPid;
          const verMatched = h.version === targetVer;
          if (pidChanged || verMatched || sawServerDownOrChanged) {
            return h;
          }
          return null;
        } catch {
          sawServerDownOrChanged = true;
          return null;
        } finally {
          if (tId) clearTimeout(tId);
        }
      };

      while (Date.now() < deadline) {
        await new Promise((r) => setTimeout(r, 250));
        const h = await probeNewServerHealthy();
        if (h) {
          if (statusTextEl) {
            statusTextEl.textContent = `¡Listo! Recargando mdv v${h.version || targetVer}...`;
          }
          window.location.reload();
          return;
        }
      }

      // Keep polling softly in background in case antivirus scan delayed process startup, without crashing WebView!
      const latePoll = setInterval(async () => {
        const h = await probeNewServerHealthy();
        if (h) {
          clearInterval(latePoll);
          window.location.reload();
        }
      }, 1200);

      throw new Error(
        `mdv v${targetVer} ya quedó instalado. Si no recarga automáticamente en unos segundos, cierra y vuelve a abrir mdv.`
      );
    } catch (err) {
      isInstallingUpdate = false;
      if (!updateBinaryInstalled) {
        workspaceStateFrozenForRestart = false;
      }
      if (laterBtn) laterBtn.disabled = false;
      if (nowBtn) {
        nowBtn.disabled = false;
        nowBtn.textContent = 'Reintentar actualización';
      }
      if (spinnerEl) spinnerEl.hidden = true;
      if (statusBox) statusBox.classList.add('is-error');
      if (statusTextEl) {
        statusTextEl.textContent = err?.message || 'Error al instalar la actualización.';
      }
    }
  }

  async function checkForAppUpdates({ manual = false } = {}) {
    if (isCheckingUpdate || isInstallingUpdate) return;
    isCheckingUpdate = true;
    if (manual) {
      showToast('Buscando actualizaciones...');
    }
    try {
      const qs = manual ? 'force=1&' : '';
      const res = await fetch(`/api/update/check?${qs}_t=${Date.now()}`, { cache: 'no-store' });
      const data = await res.json().catch(() => ({}));
      lastUpdateCheckAt = Date.now();

      if (!res.ok || !data.ok) {
        if (manual) {
          showToast(data.error || 'No se pudo comprobar actualizaciones');
        }
        return;
      }

      latestUpdateInfo = data;
      applyUpdateBadgeUi(data);

      if (data.updateAvailable) {
        const dismissed = getDismissedUpdateVersion();
        if (manual || dismissed !== data.latestVersion) {
          openUpdateModal(data);
        }
      } else if (manual) {
        showToast(`✓ Estás en la última versión (v${data.currentVersion})`);
      }
    } catch {
      if (manual) {
        showToast('Sin conexión para comprobar actualizaciones');
      }
    } finally {
      isCheckingUpdate = false;
    }
  }

  function startPeriodicUpdateChecks() {
    setTimeout(() => {
      checkForAppUpdates({ manual: false });
    }, 8000);

    setInterval(() => {
      checkForAppUpdates({ manual: false });
    }, UPDATE_POLL_INTERVAL_MS);

    document.addEventListener('visibilitychange', () => {
      if (
        document.visibilityState === 'visible' &&
        Date.now() - lastUpdateCheckAt >= UPDATE_VISIBILITY_MIN_GAP_MS
      ) {
        checkForAppUpdates({ manual: false });
      }
    });
  }

  function connectEvents() {
    const es = new EventSource('/events');
    es.onopen = () => liveDotEl?.classList.remove('is-disconnected');
    es.onerror = () => liveDotEl?.classList.add('is-disconnected');
    es.addEventListener('reload', (ev) => {
      let payload = {};
      try { payload = JSON.parse(ev.data || '{}'); } catch {}

      if (payload.reason === 'google_auth') {
        clearTimeout(googleConnectTimer);
        googleState.connecting = false;
        googleState.connected = Boolean(payload.connected);
        if (payload.email) googleState.email = payload.email;
        if (payload.name) googleState.name = payload.name;
        if (payload.connected) {
          googleState.showingSettings = false;
          googleState.authError = '';
          renderGoogleAuthCards();
          showToast(`✓ Google conectado${payload.email ? ': ' + payload.email : ''}`);
          googleState.calendar.loadedOnce = true;
          googleState.gmail.loadedOnce = true;
          loadGoogleCalendarEvents({ silent: false });
          loadGmailMessages({ reset: true });
        } else {
          if (payload.error) {
            googleState.authError = payload.error;
          }
          renderGoogleAuthCards();
        }
        return;
      }
      if (payload.reason === 'open_tab') {
        openExternalTabPayload(payload, { switchTo: true }).catch(() => {});
        return;
      }
      if (payload.reason === 'tree') {
        refreshFolderTreePreservingOpen();
        return;
      }
      const changed = payload.file;
      for (const mp of mdPanes.values()) {
        if (mp.filePath && (!changed || mp.filePath === changed)) {
          loadDocumentInPane(mp.id, mp.filePath, { preserveScroll: true, isLiveReload: true });
        }
      }
    });
  }

  // =========================================================================
  // BOOT:
  //   1) Principal WSL Terminal Pane ALWAYS open & focused on the Left (#mdv-term-zone)
  //      — restores saved workspace terminal split tree & task terminals when present!
  //   2) Tabbed Side Panel on the Right (#mdv-side-zone: [Markdown | Clickup])
  // =========================================================================
  const pendingMdRestore = [];
  function restoreTermTreeNode(savedNode, tabId = '') {
    if (!savedNode || typeof savedNode !== 'object') return null;
    if (savedNode.type === 'pane' && savedNode.kind === 'markdown') {
      const mp = createMarkdownPane({
        filePath: savedNode.filePath || '',
        relPath: savedNode.relPath || savedNode.filePath || 'Markdown',
        tabId
      });
      pendingMdRestore.push(mp);
      return mp;
    }
    if (savedNode.type === 'pane') {
      if (!savedNode.id || termPanes.has(savedNode.id)) return null;
      const pane = createTerminalPane({
        id: savedNode.id,
        tabId,
        cwd: savedNode.cwd || '',
        explicitCwd: Boolean(savedNode.explicitCwd || savedNode.cwd),
        wslDistro: savedNode.wslDistro || '',
        dedicatedInstabox: savedNode.dedicatedInstabox,
        instabox: savedNode.instabox || null,
        remoteCwd: savedNode.remoteCwd || '',
        taskMeta: savedNode.taskMeta || null,
        worktreeMeta: savedNode.worktreeMeta || null,
        pendingAutoResumeClaude: savedNode.claudeActive
          ? { sessionId: String(savedNode.claudeSessionId || '').trim() }
          : null
      });
      if (pane.taskMeta?.id && !pane.worktreeMeta) {
        taskTerminals.set(pane.taskMeta.id, pane.id);
      }
      return pane;
    }
    if (savedNode.type === 'split') {
      const first = restoreTermTreeNode(savedNode.first, tabId);
      const second = restoreTermTreeNode(savedNode.second, tabId);
      if (first && second) {
        return buildSplitBranch(first, second, savedNode.direction, savedNode.ratio);
      }
      return first || second || null;
    }
    return null;
  }

  function restoreWorkspaceTerminals(saved) {
    const liveList = Array.isArray(initCfg.livePtySessions) ? initCfg.livePtySessions : [];
    const savedTabsList =
      saved && typeof saved === 'object' && Array.isArray(saved.tabs) && saved.tabs.length > 0
        ? saved.tabs
        : null;
    const hasSavedTree = Boolean(saved && typeof saved === 'object' && saved.termTree);
    const hasSavedHidden = Boolean(
      saved && typeof saved === 'object' && Array.isArray(saved.hiddenTerms) && saved.hiddenTerms.length > 0
    );
    if (!savedTabsList && !hasSavedTree && !hasSavedHidden && liveList.length === 0) return false;

    if (saved && typeof saved.nextNodeSeq === 'number' && Number.isFinite(saved.nextNodeSeq)) {
      nextNodeSeq = Math.max(nextNodeSeq, Math.floor(saved.nextNodeSeq));
    }
    if (saved && typeof saved.nextTabSeq === 'number' && Number.isFinite(saved.nextTabSeq)) {
      nextTabSeq = Math.max(nextTabSeq, Math.floor(saved.nextTabSeq));
    }

    if (saved && Array.isArray(saved.pinnedTasks)) {
      for (const pt of saved.pinnedTasks) {
        if (pt?.id && !isNonClickUpItemKey(pt.id)) {
          cuState.pinnedTasks.set(pt.id, pt);
        }
      }
    }
    if (saved && Array.isArray(saved.pinnedGoogleEvents)) {
      for (const pev of saved.pinnedGoogleEvents) {
        if (pev?.itemKey) {
          googleState.calendar.pinnedEvents.set(pev.itemKey, pev);
        }
      }
    }
    if (saved && Array.isArray(saved.pinnedGmailMessages)) {
      for (const pm of saved.pinnedGmailMessages) {
        if (pm?.itemKey) {
          googleState.gmail.pinnedMessages.set(pm.itemKey, pm);
        }
      }
    }
    if (saved && Array.isArray(saved.pinnedGitHubBranches)) {
      for (const pbr of saved.pinnedGitHubBranches) {
        if (pbr?.itemKey) {
          ghState.pinnedBranches.set(pbr.itemKey, pbr);
        }
      }
    }

    workspaceTabs.length = 0;
    activeWorkspaceTabId = '';

    const rawTabsToRestore = savedTabsList
      ? savedTabsList
      : [
          {
            id: 'tab-1',
            title: '',
            customTitle: false,
            focusedTermPaneId: saved?.focusedTermPaneId || null,
            focusedMdPaneId: null,
            zoomedTermPaneId: null,
            termTree: hasSavedTree ? saved.termTree : null
          }
        ];

    for (const rawTab of rawTabsToRestore) {
      if (!rawTab || typeof rawTab !== 'object') continue;
      let tId = String(rawTab.id || '').trim();
      if (tId) {
        const m = /^tab-(\d+)$/.exec(tId);
        if (m) {
          const n = Number(m[1]);
          if (Number.isFinite(n) && n >= nextTabSeq) nextTabSeq = n + 1;
        }
      } else {
        tId = `tab-${nextTabSeq++}`;
      }
      if (workspaceTabs.some((t) => t.id === tId)) {
        tId = `tab-${nextTabSeq++}`;
      }
      const tabRec = {
        id: tId,
        title: String(rawTab.title || '').trim(),
        customTitle: Boolean(rawTab.customTitle && String(rawTab.title || '').trim()),
        rootTree: null,
        focusedTermPaneId: rawTab.focusedTermPaneId || null,
        focusedMdPaneId: rawTab.focusedMdPaneId || null,
        zoomedTermPaneId: rawTab.zoomedTermPaneId || null
      };
      workspaceTabs.push(tabRec);
      if (!activeWorkspaceTabId) activeWorkspaceTabId = tabRec.id;

      const restoredRoot = rawTab.termTree ? restoreTermTreeNode(rawTab.termTree, tabRec.id) : null;
      if (restoredRoot) {
        restoredRoot.el.style.flex = '1 1 100%';
        tabRec.rootTree = restoredRoot;
      }
    }

    if (workspaceTabs.length === 0) {
      ensureDefaultWorkspaceTab();
    }

    const desiredActiveTab =
      (saved?.activeTabId && getWorkspaceTabById(saved.activeTabId)) ||
      workspaceTabs.find((t) => t.rootTree) ||
      workspaceTabs[0];
    activeWorkspaceTabId = desiredActiveTab.id;

    for (const t of workspaceTabs) {
      if (!t.rootTree) continue;
      if (t.id === activeWorkspaceTabId) {
        termRootTree = t.rootTree;
        termZoneEl.appendChild(t.rootTree.el);
      } else {
        termParkEl?.appendChild(t.rootTree.el);
      }
    }

    if (hasSavedHidden) {
      for (const ht of saved.hiddenTerms) {
        if (!ht?.id || termPanes.has(ht.id)) continue;
        const hiddenTabId =
          (ht.tabId && getWorkspaceTabById(ht.tabId)?.id) || activeWorkspaceTabId;
        const hp = createTerminalPane({
          id: ht.id,
          tabId: hiddenTabId,
          cwd: ht.cwd || '',
          explicitCwd: Boolean(ht.explicitCwd || ht.cwd),
          wslDistro: ht.wslDistro || '',
          dedicatedInstabox: ht.dedicatedInstabox,
          instabox: ht.instabox || null,
          remoteCwd: ht.remoteCwd || '',
          taskMeta: ht.taskMeta || null,
          worktreeMeta: ht.worktreeMeta || null,
          pendingAutoResumeClaude: ht.claudeActive
            ? { sessionId: String(ht.claudeSessionId || '').trim() }
            : null
        });
        hp.isHidden = true;
        termParkEl?.appendChild(hp.el);
        if (hp.taskMeta?.id && !hp.worktreeMeta && !taskTerminals.has(hp.taskMeta.id)) {
          taskTerminals.set(hp.taskMeta.id, hp.id);
        }
      }
    }

    // Reattach any active daemon PTY sessions that weren't in savedWorkspaceState yet
    for (const live of liveList) {
      if (!live?.id || termPanes.has(live.id)) continue;
      const parsedLiveIbx = parseInstaboxUri(live.cwd || '');
      const liveTaskMeta = live.taskMeta?.id ? live.taskMeta : null;
      const orphanPane = createTerminalPane({
        id: live.id,
        tabId: activeWorkspaceTabId,
        cwd: parsedLiveIbx ? '' : live.cwd || '',
        explicitCwd: Boolean(live.cwd),
        wslDistro: live.wslDistro || '',
        dedicatedInstabox: false,
        instabox: parsedLiveIbx?.boxName || null,
        remoteCwd: parsedLiveIbx?.remotePath || '',
        taskMeta: liveTaskMeta
      });
      if (live.claudeActive) {
        orphanPane.claudeActive = true;
      }
      attachPaneToTermTree(orphanPane, 'vertical');
      if (liveTaskMeta?.id) {
        if (isGoogleCalendarItemKey(liveTaskMeta.id)) {
          if (!googleState.calendar.pinnedEvents.has(liveTaskMeta.id)) {
            googleState.calendar.pinnedEvents.set(liveTaskMeta.id, {
              id: liveTaskMeta.id.replace(/^gcal:/, ''),
              itemKey: liveTaskMeta.id,
              summary: liveTaskMeta.name || 'Evento Calendar',
              status: 'confirmed',
              startIso: '',
              endIso: '',
              isAllDay: false,
              htmlLink: liveTaskMeta.url || 'https://calendar.google.com',
              attendees: [],
              description: ''
            });
          }
        } else if (isGmailItemKey(liveTaskMeta.id)) {
          if (!googleState.gmail.pinnedMessages.has(liveTaskMeta.id)) {
            const tid = liveTaskMeta.id.replace(/^gmail:/, '');
            googleState.gmail.pinnedMessages.set(liveTaskMeta.id, {
              id: tid,
              threadId: tid,
              itemKey: liveTaskMeta.id,
              subject: liveTaskMeta.name || 'Correo Gmail',
              from: liveTaskMeta.status || '',
              fromName: liveTaskMeta.status || 'Gmail',
              fromEmail: '',
              to: '',
              cc: '',
              dateHeader: '',
              internalDateMs: Date.now(),
              snippet: '',
              bodyText: '',
              isUnread: false,
              isStarred: false,
              isImportant: false,
              labelIds: [],
              attachments: [],
              webUrl: liveTaskMeta.url || 'https://mail.google.com'
            });
          }
        } else if (isGitHubItemKey(liveTaskMeta.id)) {
          if (!ghState.pinnedBranches.has(liveTaskMeta.id)) {
            const rawSpec = liveTaskMeta.id.replace(/^gh:/, '');
            const [fullRepo = 'owner/repo', branchName = 'branch'] = rawSpec.split('#');
            const [ow = 'owner', rp = fullRepo] = fullRepo.split('/');
            ghState.pinnedBranches.set(liveTaskMeta.id, {
              itemKey: liveTaskMeta.id,
              owner: ow,
              repo: rp,
              repoFullName: fullRepo,
              repoUrl: `https://github.com/${fullRepo}`,
              name: branchName,
              branchUrl: liveTaskMeta.url || `https://github.com/${fullRepo}`,
              createPrUrl: `https://github.com/${fullRepo}`,
              isDefault: false,
              isRemote: true,
              isLocal: false,
              localRepoPath: null,
              localWorktreePath: null,
              commitOid: '',
              committedDate: null,
              commitMessage: liveTaskMeta.name || branchName,
              authorKey: '__unknown__',
              authorLogin: null,
              authorName: 'GitHub',
              authorInitials: 'GH',
              isMine: false,
              taskCodes: [],
              pr: null
            });
          }
        } else if (!cuState.pinnedTasks.has(liveTaskMeta.id)) {
          cuState.pinnedTasks.set(liveTaskMeta.id, {
            id: liveTaskMeta.id,
            customId: String(liveTaskMeta.code || '').replace(/^#/, ''),
            name: liveTaskMeta.name || liveTaskMeta.code || `#${liveTaskMeta.id}`,
            url: liveTaskMeta.url || '',
            status: liveTaskMeta.status || '',
            statusColor: liveTaskMeta.statusColor || ''
          });
        }
        reconcilePrimaryTaskTerminal(liveTaskMeta.id, { preferredPaneId: orphanPane.id });
      }
    }

    // Prune any completely empty non-active tabs from stale state
    for (let i = workspaceTabs.length - 1; i >= 0; i--) {
      const t = workspaceTabs[i];
      const hasAnyPane =
        Boolean(t.rootTree) ||
        Array.from(termPanes.values()).some((p) => p.tabId === t.id) ||
        Array.from(mdPanes.values()).some((m) => m.tabId === t.id);
      if (!hasAnyPane && workspaceTabs.length > 1) {
        workspaceTabs.splice(i, 1);
      }
    }
    if (!getWorkspaceTabById(activeWorkspaceTabId) && workspaceTabs.length > 0) {
      activeWorkspaceTabId = workspaceTabs[0].id;
      termRootTree = workspaceTabs[0].rootTree || null;
      if (termRootTree?.el) {
        termZoneEl.appendChild(termRootTree.el);
      }
    }

    const restoredTaskIds = new Set();
    for (const tp of termPanes.values()) {
      if (tp.taskMeta?.id) restoredTaskIds.add(tp.taskMeta.id);
    }
    for (const tid of restoredTaskIds) {
      reconcilePrimaryTaskTerminal(tid);
    }

    if (termPanes.size === 0) {
      // Sin terminales no hay a qué anclar los paneles Markdown restaurados: se descartan.
      for (const mp of Array.from(mdPanes.values())) {
        mp.dispose?.();
        mp.el.remove();
        mdPanes.delete(mp.id);
      }
      pendingMdRestore.length = 0;
      workspaceTabs.length = 0;
      activeWorkspaceTabId = '';
      termRootTree = null;
      return false;
    }

    for (const t of workspaceTabs) {
      if (!t.focusedTermPaneId || termPanes.get(t.focusedTermPaneId)?.tabId !== t.id || termPanes.get(t.focusedTermPaneId)?.isHidden) {
        t.focusedTermPaneId = firstTermLeaf(t.rootTree)?.id || null;
      }
      if (!t.focusedMdPaneId || mdPanes.get(t.focusedMdPaneId)?.tabId !== t.id) {
        const firstMdInTab = Array.from(mdPanes.values()).find((m) => m.tabId === t.id);
        t.focusedMdPaneId = firstMdInTab ? firstMdInTab.id : null;
      }
    }

    const activeTabObj = getActiveWorkspaceTab();
    termRootTree = activeTabObj?.rootTree || null;
    focusedMdPaneId = activeTabObj?.focusedMdPaneId || visibleMdPanes()[0]?.id || null;
    zoomedTermPaneId =
      activeTabObj?.zoomedTermPaneId &&
      termPanes.get(activeTabObj.zoomedTermPaneId)?.tabId === activeWorkspaceTabId &&
      !termPanes.get(activeTabObj.zoomedTermPaneId)?.isHidden
        ? activeTabObj.zoomedTermPaneId
        : null;

    const reqFocusId = activeTabObj?.focusedTermPaneId || saved?.focusedTermPaneId || null;
    const reqFocus = reqFocusId ? termPanes.get(reqFocusId) : null;
    const initialLeaf =
      (reqFocus && !isPaneEffectivelyHidden(reqFocus) ? reqFocus : null) ||
      firstTermLeaf(termRootTree);
    focusedTermPaneId = initialLeaf ? initialLeaf.id : null;
    syncActiveTabRecordFromGlobals();

    // Pre-seed claimed auto-resume session IDs across all restored tabs & hidden panes BEFORE booting
    // WebSockets so a fallback `--continue` lookup can never steal another restored pane's saved UUID!
    claimedAutoResumeSessionIds.clear();
    claimedAutoResumeCwds.clear();
    for (const tp of termPanes.values()) {
      const preSid = String(tp.pendingAutoResumeClaude?.sessionId || '').trim();
      if (preSid && /^[A-Za-z0-9._-]+$/.test(preSid)) {
        claimedAutoResumeSessionIds.add(preSid);
        const preCwd =
          (!tp.instabox && !parseInstaboxUri(tp.liveCwd) && tp.liveCwd) ||
          (!tp.instabox && tp.cwd) ||
          '';
        const normPreCwd = normalizeComparablePath(preCwd);
        if (normPreCwd) claimedAutoResumeCwds.add(normPreCwd);
      }
    }

    for (const tp of termPanes.values()) {
      tp.boot();
    }
    for (const mp of pendingMdRestore.splice(0)) {
      if (mp.filePath) loadDocumentInPane(mp.id, mp.filePath, { preserveScroll: false }).catch(() => {});
    }
    renderWorkspaceTabBar();
    return true;
  }

  if (initCfg.maximized) {
    try {
      if (window.outerWidth < screen.availWidth - 24 || window.outerHeight < screen.availHeight - 24) {
        window.moveTo(screen.availLeft || 0, screen.availTop || 0);
        window.resizeTo(screen.availWidth, screen.availHeight);
      }
    } catch {}
  }

  workspaceRestoring = true;

  const explicitDocPassed = (!initCfg.dirMode && Boolean(initCfg.currentFile)) || Boolean(initCfg.splitFile);
  const savedWs = initCfg.savedWorkspaceState || null;
  if (!explicitDocPassed && savedWs?.sideZoneHidden) {
    document.body.classList.add('hide-side-zone');
    localStorage.setItem('mdv-hide-side', '1');
  }

  const restoredTerms = restoreWorkspaceTerminals(savedWs);
  let bootDocsHandledByTab = false;
  if (!restoredTerms) {
    const defTab = ensureDefaultWorkspaceTab();
    const bootSpawnSpec = initCfg.startupOpenDir
      ? resolveExternalSpawnSpec({
          cwd: initCfg.startupOpenDir,
          wslDistro: initCfg.wsl?.currentHostDistro || ''
        })
      : resolveHomeSpawnSpec();
    const rootTermPane = createTerminalPane({
      tabId: defTab.id,
      cwd: bootSpawnSpec.cwd,
      explicitCwd: bootSpawnSpec.explicitCwd,
      wslDistro: bootSpawnSpec.wslDistro,
      dedicatedInstabox: bootSpawnSpec.dedicatedInstabox,
      instabox: bootSpawnSpec.instabox,
      remoteCwd: bootSpawnSpec.remoteCwd
    });
    rootTermPane.el.style.flex = '1 1 100%';
    termRootTree = rootTermPane;
    defTab.rootTree = rootTermPane;
    defTab.focusedTermPaneId = rootTermPane.id;
    termZoneEl.appendChild(rootTermPane.el);
    focusedTermPaneId = rootTermPane.id;
    rootTermPane.boot();
    renderWorkspaceTabBar();
  } else if (initCfg.startupOpenDir || initCfg.startupNewTab) {
    // Saved tabs were restored from unified `primary.json`, AND an external CLI argument
    // (`mdv /other/path` or `mdv --new-tab`) asked for a new view: open it as a tab without mutating Home!
    createWorkspaceTab({
      switchTo: true,
      spawnDefaultTerm: true,
      cwd: initCfg.startupOpenDir || '',
      wslDistro: initCfg.startupOpenDir ? initCfg.wsl?.currentHostDistro || '' : ''
    });
  }

  if (Array.isArray(initCfg.pendingOpenTabs) && initCfg.pendingOpenTabs.length > 0) {
    bootDocsHandledByTab = true;
    (async () => {
      for (const req of initCfg.pendingOpenTabs) {
        await openExternalTabPayload(req, { switchTo: true });
      }
    })().catch(() => {});
  }

  applyPlatformShortcutLabels();
  applyUiScale(uiScale, false);
  applyFontPt(fontPt, false);
  syncMusicWidgetUi();
  if (musicState.enabled) {
    startMusicPolling();
  }
  if (mbState.enabled) {
    setMiniBrowserEnabled(true, { announce: false });
  } else {
    syncMiniBrowserUi();
  }

  const initialTab = normalizeSideTabName(savedWs?.activeSideTab || localStorage.getItem('mdv-side-tab') || 'clickup');
  if (savedWs?.sideZoneHidden && !explicitDocPassed) {
    activeSideTab = initialTab;
    sideZoneEl?.setAttribute('data-active-tab', initialTab);
    if (tabMarkdownPanelEl) tabMarkdownPanelEl.hidden = true;
    if (tabClickupPanelEl) tabClickupPanelEl.hidden = initialTab !== 'clickup';
    if (tabCalendarPanelEl) tabCalendarPanelEl.hidden = initialTab !== 'calendar';
    if (tabMailPanelEl) tabMailPanelEl.hidden = initialTab !== 'mail';
    if (tabGithubPanelEl) tabGithubPanelEl.hidden = initialTab !== 'github';
    if (mdToolbarEl) mdToolbarEl.hidden = true;
    if (cuToolbarEl) cuToolbarEl.hidden = initialTab !== 'clickup';
    if (gcalToolbarEl) gcalToolbarEl.hidden = initialTab !== 'calendar';
    if (gmailToolbarEl) gmailToolbarEl.hidden = initialTab !== 'mail';
    if (ghToolbarEl) ghToolbarEl.hidden = initialTab !== 'github';
    syncTabButtonsUi();
    if (initialTab === 'clickup') ensureClickUpBootstrapped();
    else if (initialTab === 'calendar') ensureGoogleCalendarBootstrapped();
    else if (initialTab === 'mail') ensureGmailBootstrapped();
    else if (initialTab === 'github') ensureGitHubBootstrapped();
  } else {
    switchSideTab(initialTab, { focusTab: false, announce: false });
  }
  renderGoogleAuthCards();
  if (googleState.connected) {
    setTimeout(() => {
      if (googleState.connected && !googleState.calendar.loadedOnce) {
        ensureGoogleCalendarBootstrapped();
      }
      if (googleState.connected && !googleState.gmail.loadedOnce) {
        ensureGmailBootstrapped();
      }
    }, 1100);
  }

  workspaceRestoring = false;

  // Principal view is always Terminals!
  postNativeWin(`title:${document.title}`);
  if (focusedTermPaneId) {
    setFocusZone('terminal', focusedTermPaneId, false);
  }
  updateZoneCounts();
  scheduleSaveWorkspaceState();
  refreshTaskTerminalWorktrees();
  connectEvents();
  startMdActivityPolling();
  if (initCfg.homeSuggestion) {
    setTimeout(() => showHomeSuggestionDialog(initCfg.homeSuggestion), 900);
  }
  startPeriodicUpdateChecks();
  setTimeout(() => refreshErrorLogBadgeCount(), 1400);

  // `mdv archivo.md`: el documento se abre como panel a la derecha de la terminal principal.
  const bootDocs = [];
  if (!bootDocsHandledByTab) {
    if (!initCfg.dirMode && initCfg.currentFile) bootDocs.push(initCfg.currentFile);
    if (initCfg.splitFile && initCfg.splitFile !== initCfg.currentFile) bootDocs.push(initCfg.splitFile);
  }
  if (bootDocs.length) {
    (async () => {
      const first = await openMarkdownBeside(focusedTermPaneId, bootDocs[0], {
        direction: initCfg.splitDirection || 'vertical',
        focus: false
      });
      if (bootDocs[1] && first) {
        await splitMarkdownPane(first.id, initCfg.splitDirection || 'vertical', bootDocs[1]);
      }
      if (focusedTermPaneId) {
        setFocusZone('terminal', focusedTermPaneId, false);
      }
    })().catch(() => {});
  }
})();
