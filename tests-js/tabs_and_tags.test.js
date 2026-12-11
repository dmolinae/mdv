const fs = require('fs');
const test = require('node:test');
const assert = require('node:assert');

const src = fs.readFileSync(__dirname + '/../assets/app.js', 'utf8');

function extractBlock(startMarker, endMarker) {
  const s = src.indexOf(startMarker);
  const e = src.indexOf(endMarker, s);
  assert.ok(s >= 0, `Missing start marker: ${startMarker}`);
  assert.ok(e > s, `Missing end marker: ${endMarker}`);
  return src.slice(s, e);
}

test('workspace tabs helpers scope panes and derive titles accurately', () => {
  const blockA = extractBlock(
    'function getWorkspaceTabById(tabId)',
    'function firstTermLeaf(node)'
  );
  const blockB = extractBlock(
    'function deriveWorkspaceTabDisplayTitle(tab, index = 0)',
    'function renderWorkspaceTabBar()'
  );

  const factory = new Function(`
    const workspaceTabs = [];
    let activeWorkspaceTabId = '';
    let nextTabSeq = 1;
    let termRootTree = null;
    let focusedTermPaneId = null;
    let focusedMdPaneId = null;
    let zoomedTermPaneId = null;
    const termPanes = new Map();
    const mdPanes = new Map();
    const initCfg = { workspaceDir: '/home/dev/workspace' };
    function normalizeComparablePath(raw) {
      return String(raw || '').trim().replace(/\\\\/g, '/').replace(/\\/+$/, '').toLowerCase();
    }
    ${blockA}
    ${blockB}
    return {
      workspaceTabs,
      termPanes,
      mdPanes,
      setState(s) {
        if ('activeWorkspaceTabId' in s) activeWorkspaceTabId = s.activeWorkspaceTabId;
        if ('focusedTermPaneId' in s) focusedTermPaneId = s.focusedTermPaneId;
        if ('focusedMdPaneId' in s) focusedMdPaneId = s.focusedMdPaneId;
      },
      ensureDefaultWorkspaceTab,
      isPaneParkedOffTab,
      isPaneEffectivelyHidden,
      visibleTermPanes,
      visibleMdPanes,
      treePaneMap,
      deriveWorkspaceTabDisplayTitle
    };
  `);

  const h = factory();
  const tab1 = h.ensureDefaultWorkspaceTab();
  assert.strictEqual(tab1.id, 'tab-1');
  // With a single tab, header button keeps classic "Terminales" label
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(tab1, 0), 'Terminales');

  h.workspaceTabs.push({
    id: 'tab-2',
    title: 'Backend Release',
    customTitle: true,
    rootTree: null,
    focusedTermPaneId: 'term-2',
    focusedMdPaneId: null,
    zoomedTermPaneId: null
  });

  const p1 = {
    id: 'term-1',
    tabId: 'tab-1',
    isHidden: false,
    taskMeta: { id: 't1', code: 'FIN-42', name: 'Add tabs' }
  };
  const p2 = {
    id: 'term-2',
    tabId: 'tab-2',
    isHidden: false,
    liveCwd: '/home/dev/code/mdv'
  };
  const m1 = { id: 'md-1', tabId: 'tab-1', relPath: 'docs/plan.md' };
  const m2 = { id: 'md-2', tabId: 'tab-2', relPath: 'README.md' };

  h.termPanes.set(p1.id, p1);
  h.termPanes.set(p2.id, p2);
  h.mdPanes.set(m1.id, m1);
  h.mdPanes.set(m2.id, m2);

  h.setState({ activeWorkspaceTabId: 'tab-1', focusedTermPaneId: 'term-1' });
  assert.strictEqual(h.isPaneParkedOffTab(p1), false);
  assert.strictEqual(h.isPaneParkedOffTab(p2), true);
  assert.strictEqual(h.isPaneEffectivelyHidden(p2), true);
  assert.deepStrictEqual(
    h.visibleTermPanes().map((p) => p.id),
    ['term-1']
  );
  assert.deepStrictEqual(
    h.visibleMdPanes().map((m) => m.id),
    ['md-1']
  );
  assert.deepStrictEqual(Array.from(h.treePaneMap().keys()), ['term-1', 'md-1']);

  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(tab1, 0), 'FIN-42');
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(h.workspaceTabs[1], 1), 'Backend Release');

  // Removing customTitle falls back to directory basename when different from Home, or "Term 2" when in Home
  h.workspaceTabs[1].customTitle = false;
  h.workspaceTabs[1].title = '';
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(h.workspaceTabs[1], 1), 'mdv');
  p2.liveCwd = '/home/dev/workspace';
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(h.workspaceTabs[1], 1), 'Term 2');
});

test('ClickUp card tag chips and Space tag merging', () => {
  const tagBlock = extractBlock(
    'const CU_NEW_TAG_COLORS =',
    'async function fetchSpaceTagsForClickUpSpace'
  );

  const factory = new Function(`
    const cuState = {
      tasks: [],
      pinnedTasks: new Map(),
      spaceTagsBySpaceId: new Map()
    };
    const cuTaskListEl = null;
    function sanitizeCssColor(raw) {
      const s = String(raw || '').trim();
      return /^#[0-9a-fA-F]{3,8}$/.test(s) ? s : '';
    }
    function escapeHtmlAttr(str) {
      return String(str ?? '').replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
    }
    function escapeHtmlText(str) {
      return escapeHtmlAttr(str);
    }
    function findClickUpTaskById(id) {
      return cuState.tasks.find((t) => t.id === id) || cuState.pinnedTasks.get(id) || null;
    }
    function getMergedAllKnownTasks() {
      return cuState.tasks;
    }
    ${tagBlock}
    return {
      cuState,
      renderClickUpTaskTagsRowHtml,
      getMergedSpaceTagsForTask,
      applyLocalClickUpTaskTagsPatch
    };
  `);

  const h = factory();
  const task = {
    id: '86abc',
    spaceId: 'sp-1',
    tags: [{ name: 'urgente', bgColor: '#ef4444', fgColor: '#ffffff' }]
  };
  const siblingTask = {
    id: '86def',
    spaceId: 'sp-1',
    tags: [{ name: 'frontend', bgColor: '#3b82f6', fgColor: '#ffffff' }]
  };
  const otherSpaceTask = {
    id: '86zzz',
    spaceId: 'sp-2',
    tags: [{ name: 'infra', bgColor: '#10b981', fgColor: '#ffffff' }]
  };
  h.cuState.tasks.push(task, siblingTask, otherSpaceTask);
  h.cuState.spaceTagsBySpaceId.set('sp-1', [
    { name: 'Urgente', bgColor: '#ef4444', fgColor: '#ffffff' },
    { name: 'qa', bgColor: '#8b5cf6', fgColor: '#ffffff' }
  ]);

  const html = h.renderClickUpTaskTagsRowHtml(task);
  assert.ok(html.includes('urgente'));
  assert.ok(html.includes('--cu-tag-color:#ef4444'));
  assert.ok(html.includes('data-cu-remove-tag="urgente"'));
  assert.ok(html.includes('data-cu-add-tag="86abc"'));

  const merged = h.getMergedSpaceTagsForTask(task).map((t) => t.name.toLowerCase()).sort();
  assert.deepStrictEqual(merged, ['frontend', 'qa', 'urgente']);

  h.applyLocalClickUpTaskTagsPatch('86abc', (prev) => [
    ...prev,
    { name: 'qa', bgColor: '#8b5cf6', fgColor: '#ffffff' }
  ]);
  assert.strictEqual(task.tags.length, 2);
});

test('ClickUp grouping supports status, assignee, creator, and collapsible groups', () => {
  const creatorAndAssigneeBlock = extractBlock(
    'function getClickUpTaskCreatorInfo(task)',
    'function getMergedAllKnownTasks()'
  );
  const groupCollapseBlock = extractBlock(
    'const OPEN_CU_TERMS_GROUP_KEY = \'__open_terms__\';',
    'function renderClickUpTasksList()'
  );

  const factory = new Function(`
    const storage = new Map();
    const localStorage = {
      getItem: (k) => (storage.has(k) ? storage.get(k) : null),
      setItem: (k, v) => storage.set(k, String(v))
    };
    const cuState = {
      currentUserId: 99,
      assigneeFilter: 'all',
      groupBy: 'status',
      collapsedGroups: new Set(),
      selectedIdx: -1
    };
    const openTerms = new Set();
    let renderCalls = 0;
    const cuTaskListEl = null;
    function sanitizeCssColor(c) { return c || ''; }
    function cleanStatusCore(s) { return String(s || '').trim().toLowerCase(); }
    function taskHasOpenTerminal(t) { return openTerms.has(t.id); }
    function compareClickUpTasksByStatus(a, b) {
      return String(a.status || '').localeCompare(String(b.status || ''));
    }
    function getFilteredClickUpTasks() { return []; }
    function renderClickUpTasksList() { renderCalls++; }
    ${creatorAndAssigneeBlock}
    ${groupCollapseBlock}
    return {
      cuState,
      storage,
      openTerms,
      getRenderCalls: () => renderCalls,
      getClickUpTaskAssigneeInfo,
      getClickUpTaskRenderGroupKey,
      toggleClickUpGroupCollapsed,
      sortClickUpTasksForView
    };
  `);

  const h = factory();
  const tAssigned = {
    id: 't1',
    status: 'IN PROGRESS',
    assignees: [{ id: 99, name: 'Diego Molina', initials: 'DM', color: '#3b82f6' }],
    creator: { id: 10, name: 'Ana Rojas', initials: 'AR', color: '#10b981' }
  };
  const tUnassigned = {
    id: 't2',
    status: 'REVIEW',
    assignees: [],
    creator: { id: 99, name: 'Diego Molina', initials: 'DM', color: '#3b82f6' }
  };

  // Status group key
  assert.strictEqual(h.getClickUpTaskRenderGroupKey(tAssigned), 'status:in progress');

  // Assignee group key & sorting (current user first, unassigned last)
  h.cuState.groupBy = 'assignee';
  assert.strictEqual(h.getClickUpTaskRenderGroupKey(tAssigned), 'assignee:id:99');
  assert.strictEqual(h.getClickUpTaskRenderGroupKey(tUnassigned), 'assignee:__unassigned__');
  const sortedByAssignee = h.sortClickUpTasksForView([tUnassigned, tAssigned]);
  assert.deepStrictEqual(sortedByAssignee.map((t) => t.id), ['t1', 't2']);

  // Open terminal overrides group key to pinned top group
  h.openTerms.add('t2');
  assert.strictEqual(h.getClickUpTaskRenderGroupKey(tUnassigned), '__open_terms__');

  // Collapsing & re-expanding persists in localStorage
  assert.strictEqual(h.toggleClickUpGroupCollapsed('assignee:id:99'), true);
  assert.strictEqual(h.cuState.collapsedGroups.has('assignee:id:99'), true);
  assert.deepStrictEqual(JSON.parse(h.storage.get('mdv-cu-collapsed-groups')), ['assignee:id:99']);

  assert.strictEqual(h.toggleClickUpGroupCollapsed('assignee:id:99'), false);
  assert.strictEqual(h.cuState.collapsedGroups.has('assignee:id:99'), false);
  assert.deepStrictEqual(JSON.parse(h.storage.get('mdv-cu-collapsed-groups')), []);
  assert.strictEqual(h.getRenderCalls(), 2);
});

test('GitHub tab filters branches by project, PR state, own vs team, and collapsible project groups', () => {
  const sideTabsBlock = extractBlock(
    "const SIDE_TABS = ['clickup', 'calendar', 'mail', 'github'];",
    'function switchSideTab('
  );
  const ghFilteringBlock = extractBlock(
    'function getMergedAllGitHubBranches()',
    'function renderGitHubPrPillHtml(pr)'
  );

  const factory = new Function(`
    const storage = new Map();
    const localStorage = {
      getItem: (k) => (storage.has(k) ? storage.get(k) : null),
      setItem: (k, v) => storage.set(k, String(v))
    };
    const openTerms = new Set();
    let searchValue = '';
    const ghSearchInput = { get value() { return searchValue; } };
    const ghListEl = null;
    const ghAuthorTabsEl = null;
    const ghAuthorScrollEl = null;
    const ghAuthorOs = null;
    const ghProjectSelect = null;
    const ghProjectCombobox = null;
    let renderCalls = 0;
    const ghState = {
      connected: true,
      viewer: { login: 'dmolinae', name: 'Daniel Molina' },
      projectFilter: 'all',
      prFilter: 'active',
      authorFilter: 'team',
      collapsedGroups: new Set(),
      projects: [],
      branches: [],
      authors: [],
      pinnedBranches: new Map(),
      selectedIdx: -1
    };
    function githubItemHasOpenTerminal(k) { return openTerms.has(k); }
    function escapeHtmlText(s) { return String(s ?? ''); }
    function escapeHtmlAttr(s) { return String(s ?? ''); }
    function renderGitHubBranchesList() { renderCalls++; }
    ${sideTabsBlock}
    ${ghFilteringBlock}
    return {
      SIDE_TABS,
      ghState,
      storage,
      openTerms,
      setSearch: (v) => { searchValue = v; },
      getRenderCalls: () => renderCalls,
      buildGitHubAuthorSubTabs,
      getFilteredGitHubBranches,
      getGitHubBranchRenderGroupKey,
      toggleGitHubGroupCollapsed
    };
  `);

  const h = factory();
  assert.deepStrictEqual(h.SIDE_TABS, ['clickup', 'calendar', 'mail', 'github']);

  const bMain = {
    itemKey: 'gh:org/sietea#main',
    repo: 'sietea',
    repoFullName: 'org/sietea',
    name: 'main',
    isDefault: true,
    isMine: true,
    authorKey: 'login:dmolinae',
    authorLogin: 'dmolinae',
    authorName: 'Daniel Molina',
    authorInitials: 'DM',
    taskCodes: [],
    pr: null
  };
  const bMineWithPr = {
    itemKey: 'gh:org/sietea#DEV-4872/auth',
    repo: 'sietea',
    repoFullName: 'org/sietea',
    name: 'DEV-4872/auth',
    isDefault: false,
    isMine: true,
    authorKey: 'login:dmolinae',
    authorLogin: 'dmolinae',
    authorName: 'Daniel Molina',
    authorInitials: 'DM',
    taskCodes: ['DEV-4872'],
    pr: { number: 142, state: 'OPEN', title: 'DEV-4872 fix auth', statusLabel: 'Aprobado' }
  };
  const bTeammateNoPr = {
    itemKey: 'gh:org/dashboard#DEV-4901/chart',
    repo: 'dashboard',
    repoFullName: 'org/dashboard',
    name: 'DEV-4901/chart',
    isDefault: false,
    isMine: false,
    authorKey: 'login:arojas',
    authorLogin: 'arojas',
    authorName: 'Ana Rojas',
    authorInitials: 'AR',
    taskCodes: ['DEV-4901'],
    pr: null
  };

  h.ghState.branches.push(bMain, bMineWithPr, bTeammateNoPr);

  // Author subtabs: Equipo (2), Mías (1), Ana (1)
  const tabs = h.buildGitHubAuthorSubTabs();
  assert.deepStrictEqual(
    tabs.map((t) => ({ id: t.id, label: t.label, count: t.count })),
    [
      { id: 'team', label: 'Equipo', count: 2 },
      { id: 'mine', label: 'Mías', count: 1 },
      { id: 'login:arojas', label: 'Ana', count: 1 }
    ]
  );

  // Filter by Mías vs Equipo vs Teammate
  h.ghState.authorFilter = 'mine';
  assert.deepStrictEqual(h.getFilteredGitHubBranches().map((b) => b.name), ['DEV-4872/auth']);

  h.ghState.authorFilter = 'login:arojas';
  assert.deepStrictEqual(h.getFilteredGitHubBranches().map((b) => b.name), ['DEV-4901/chart']);

  // Filter by PR state (with_pr vs without_pr vs all)
  h.ghState.authorFilter = 'team';
  h.ghState.prFilter = 'with_pr';
  assert.deepStrictEqual(h.getFilteredGitHubBranches().map((b) => b.name), ['DEV-4872/auth']);

  h.ghState.prFilter = 'without_pr';
  assert.deepStrictEqual(h.getFilteredGitHubBranches().map((b) => b.name), ['DEV-4901/chart']);

  h.ghState.prFilter = 'all';
  assert.strictEqual(h.getFilteredGitHubBranches().length, 3);

  // Filter by project and text query
  h.ghState.prFilter = 'active';
  h.ghState.projectFilter = 'org/sietea';
  assert.deepStrictEqual(h.getFilteredGitHubBranches().map((b) => b.name), ['DEV-4872/auth']);

  h.ghState.projectFilter = 'all';
  h.setSearch('#142');
  assert.deepStrictEqual(h.getFilteredGitHubBranches().map((b) => b.name), ['DEV-4872/auth']);
  h.setSearch('');

  // Project group keys & collapsing
  assert.strictEqual(h.getGitHubBranchRenderGroupKey(bMineWithPr), 'project:org/sietea');
  assert.strictEqual(h.toggleGitHubGroupCollapsed('project:org/sietea'), true);
  assert.deepStrictEqual(JSON.parse(h.storage.get('mdv-gh-collapsed-groups')), ['project:org/sietea']);
  assert.strictEqual(h.toggleGitHubGroupCollapsed('project:org/sietea'), false);
});

test('directional pane movement rebalances contiguous axes evenly without swapping', () => {
  assert.strictEqual(src.includes('function swapTreeLeaves'), false);

  const axisBlock = extractBlock(
    'function countSameAxisSpan(node, axisDir)',
    'function insertPaneAroundTarget('
  );

  const factory = new Function(`
    function applyBranchSizes(b) {
      b.appliedRatio = b.ratio;
    }
    function findParentBranch(root, target) {
      if (!root || root.type !== 'split') return null;
      if (root.first === target || root.second === target) return root;
      return findParentBranch(root.first, target) || findParentBranch(root.second, target);
    }
    let termRootTree = null;
    ${axisBlock}
    return {
      setRoot: (r) => { termRootTree = r; },
      countSameAxisSpan,
      rebalanceContiguousAxis,
      rebalanceAroundNode
    };
  `);

  const h = factory();
  // 3 vertical columns: A | (B | C) => outer ratio 1/3, inner ratio 1/2
  const innerCols = { type: 'split', direction: 'vertical', ratio: 0.8, first: { id: 'B' }, second: { id: 'C' } };
  const outerCols = { type: 'split', direction: 'vertical', ratio: 0.4, first: { id: 'A' }, second: innerCols };
  h.setRoot(outerCols);
  h.rebalanceAroundNode(innerCols);
  assert.ok(Math.abs(outerCols.ratio - 1 / 3) < 1e-6);
  assert.ok(Math.abs(innerCols.ratio - 0.5) < 1e-6);

  // Mixed orthogonal layout: D | (A / B) => outer vertical stays 50/50, inner horizontal stays 50/50
  const rightStack = { type: 'split', direction: 'horizontal', ratio: 0.2, first: { id: 'A' }, second: { id: 'B' } };
  const twoCols = { type: 'split', direction: 'vertical', ratio: 0.3, first: { id: 'D' }, second: rightStack };
  h.setRoot(twoCols);
  h.rebalanceAroundNode(twoCols);
  h.rebalanceAroundNode(rightStack);
  assert.ok(Math.abs(twoCols.ratio - 0.5) < 1e-6);
  assert.ok(Math.abs(rightStack.ratio - 0.5) < 1e-6);
});

test('mini browser resolves YouTube full-bleed embeds, searches, and arbitrary URLs', () => {
  const mbBlock = extractBlock(
    'function parseYouTubeStartSeconds(rawVal)',
    'const mbState = {'
  );

  const factory = new Function(`
    const location = { hostname: '127.0.0.1' };
    ${mbBlock}
    return { parseYouTubeStartSeconds, resolveMiniBrowserTarget };
  `);

  const h = factory();
  assert.strictEqual(h.parseYouTubeStartSeconds('1m30s'), 90);
  assert.strictEqual(h.parseYouTubeStartSeconds('45'), 45);

  const ytWatch = h.resolveMiniBrowserTarget('https://www.youtube.com/watch?v=jfKfPfyJRdk&t=1m30s', {
    autoplay: true,
    nativeWebview: true
  });
  assert.strictEqual(ytWatch.kind, 'embed');
  assert.strictEqual(ytWatch.provider, 'youtube');
  assert.strictEqual(ytWatch.isMediaEmbed, true);
  assert.strictEqual(ytWatch.nativeUrl, 'https://www.youtube.com/watch?v=jfKfPfyJRdk&t=90s');
  assert.ok(ytWatch.embedUrl.includes('https://www.youtube-nocookie.com/embed/jfKfPfyJRdk?'));
  assert.ok(ytWatch.embedUrl.includes('autoplay=1'));
  assert.ok(ytWatch.embedUrl.includes('start=90'));

  const ytShort = h.resolveMiniBrowserTarget('youtu.be/dQw4w9WgXcQ', {
    autoplay: false,
    nativeWebview: true
  });
  assert.strictEqual(ytShort.kind, 'embed');
  assert.strictEqual(ytShort.nativeUrl, 'https://www.youtube.com/watch?v=dQw4w9WgXcQ');
  assert.ok(ytShort.embedUrl.includes('autoplay=0'));

  const ytHomeFallback = h.resolveMiniBrowserTarget('https://www.youtube.com', {
    nativeWebview: false
  });
  assert.strictEqual(ytHomeFallback.kind, 'home');

  const ytHomeNative = h.resolveMiniBrowserTarget('https://www.youtube.com', {
    nativeWebview: true
  });
  assert.strictEqual(ytHomeNative.kind, 'url');
  assert.strictEqual(ytHomeNative.nativeUrl, 'https://www.youtube.com/');

  const ytQuery = h.resolveMiniBrowserTarget('lofi hip hop radio');
  assert.strictEqual(ytQuery.kind, 'yt_search');
  assert.strictEqual(ytQuery.query, 'lofi hip hop radio');

  const localDev = h.resolveMiniBrowserTarget('localhost:3000/app');
  assert.strictEqual(localDev.kind, 'url');
  assert.strictEqual(localDev.embedUrl, 'http://localhost:3000/app');

  const extDoc = h.resolveMiniBrowserTarget('docs.rs/tokio');
  assert.strictEqual(extDoc.kind, 'url');
  assert.strictEqual(extDoc.embedUrl, 'https://docs.rs/tokio');

  // Verify sidebar docking helper logic (keeps sidebar tabs above & falls back when sidebar hidden/fullscreen/minimized)
  const dockBlock = extractBlock(
    'function isMiniBrowserEffectivelyDocked()',
    'function isMiniBrowserEffectivelyBorderless()'
  );
  const dockFactory = new Function(`
    const mbState = { enabled: true, docked: true, minimized: false, fullscreen: false };
    const sideZoneEl = {};
    const mbSideDockSlotEl = {};
    let bodyClasses = new Set();
    const document = { body: { classList: { contains: (c) => bodyClasses.has(c) } } };
    ${dockBlock}
    return {
      mbState,
      setBodyClass(c, on) { if (on) bodyClasses.add(c); else bodyClasses.delete(c); },
      isMiniBrowserEffectivelyDocked
    };
  `);
  const d = dockFactory();
  assert.strictEqual(d.isMiniBrowserEffectivelyDocked(), true);
  d.setBodyClass('hide-side-zone', true);
  assert.strictEqual(d.isMiniBrowserEffectivelyDocked(), false);
  d.setBodyClass('hide-side-zone', false);
  d.mbState.minimized = true;
  assert.strictEqual(d.isMiniBrowserEffectivelyDocked(), false);
  d.mbState.minimized = false;
  d.mbState.fullscreen = true;
  assert.strictEqual(d.isMiniBrowserEffectivelyDocked(), false);
  d.mbState.fullscreen = false;
  assert.strictEqual(d.isMiniBrowserEffectivelyDocked(), true);
});

test('macOS Option+Enter sends a single ESC+CR newline without keypress CR double-fire', () => {
  const customKeyBlock = extractBlock(
    'let lastMacOptionEnterAt = 0;',
    'function eShiftOrCopy(ev)'
  );

  const factory = new Function(`
    const isMacPlatform = true;
    const isWindowsPlatform = false;
    const disposed = false;
    let lastWindowFocusAt = 0;
    let lastWindowBlurAt = 0;
    const sent = [];
    let customHandler = null;
    const beforeInputListeners = [];
    const wrapEl = {
      addEventListener(type, fn) {
        if (type === 'beforeinput') beforeInputListeners.push(fn);
      }
    };
    const term = {
      textarea: { value: 'stray' },
      hasSelection: () => false,
      attachCustomKeyEventHandler(fn) { customHandler = fn; }
    };
    const pane = { openSearch() {} };
    function isBrowserPickerOpen() { return false; }
    function deliverUserKeystroke(seq) { sent.push(seq); }
    function copyTextToClipboard() {}
    function readTextFromClipboard() { return Promise.resolve(''); }
    function deliverPasteText() {}
    function eShiftOrCopy(ev) { return Boolean(ev.shiftKey && !ev.altKey && !ev.metaKey); }
    ${customKeyBlock}
    return {
      sent,
      term,
      fireKey(ev) { return customHandler(ev); },
      fireBeforeInput(ev) { beforeInputListeners.forEach((fn) => fn(ev)); }
    };
  `);

  const h = factory();
  const mkEv = (type, extra = {}) => {
    let prevented = false;
    return {
      type,
      altKey: true,
      ctrlKey: false,
      metaKey: false,
      shiftKey: false,
      code: 'Enter',
      key: 'Enter',
      keyCode: 13,
      preventDefault() { prevented = true; },
      stopPropagation() {},
      wasPrevented: () => prevented,
      ...extra
    };
  };

  // keydown -> returns false, prevents default, sends exactly one '\x1b\r'
  const kd = mkEv('keydown');
  assert.strictEqual(h.fireKey(kd), false);
  assert.strictEqual(kd.wasPrevented(), true);
  assert.deepStrictEqual(h.sent, ['\x1b\r']);
  assert.strictEqual(h.term.textarea.value, '');

  // subsequent keypress & keyup -> return false without sending extra '\r'
  const kp = mkEv('keypress');
  assert.strictEqual(h.fireKey(kp), false);
  assert.strictEqual(kp.wasPrevented(), true);
  assert.deepStrictEqual(h.sent, ['\x1b\r']);

  // WKWebView insertLineBreak beforeinput -> prevented
  let biPrevented = false;
  h.fireBeforeInput({
    inputType: 'insertLineBreak',
    data: null,
    preventDefault() { biPrevented = true; },
    stopPropagation() {}
  });
  assert.strictEqual(biPrevented, true);

  // International Option+key (e.g. Option+2 for '@') still returns true for native typing
  const optAt = mkEv('keydown', { code: 'Digit2', key: '@', keyCode: 50 });
  assert.strictEqual(h.fireKey(optAt), true);
});
