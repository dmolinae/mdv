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
    'function cleanClaudeTabTitle(raw)',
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
    let currentTabNamingMode = 'auto';
    const tabNamingSelect = null;
    const tabNamingCombobox = null;
    const TAB_NAMING_MODES = new Set(['auto', 'claude', 'folder', 'manual']);
    function normalizeTabNamingMode(raw) {
      const v = String(raw || '').trim().toLowerCase();
      return TAB_NAMING_MODES.has(v) ? v : 'auto';
    }
    function renderWorkspaceTabBar() {}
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
        if ('currentTabNamingMode' in s) currentTabNamingMode = normalizeTabNamingMode(s.currentTabNamingMode);
      },
      ensureDefaultWorkspaceTab,
      isPaneParkedOffTab,
      isPaneEffectivelyHidden,
      visibleTermPanes,
      visibleMdPanes,
      treePaneMap,
      cleanClaudeTabTitle,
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

  // Claude session naming mode uses detected Claude session title (stripping TUI spinner glyphs)
  assert.strictEqual(h.cleanClaudeTabTitle('✳ Auditoría client-manager'), 'Auditoría client-manager');
  assert.strictEqual(h.cleanClaudeTabTitle('user@mac:~/repo'), '');
  assert.strictEqual(h.cleanClaudeTabTitle('Claude Code'), '');
  p2.claudeActive = true;
  p2.lastOscTitle = '⠐ Debug permisos OAuth';
  h.setState({ currentTabNamingMode: 'claude' });
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(h.workspaceTabs[1], 1), 'Debug permisos OAuth');
  // Explicit customTitle always wins over Claude session title
  h.workspaceTabs[1].title = 'Mi pestaña fija';
  h.workspaceTabs[1].customTitle = true;
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(h.workspaceTabs[1], 1), 'Mi pestaña fija');

  // Folder mode ignores ClickUp taskMeta and uses folder/default
  h.setState({ currentTabNamingMode: 'folder' });
  p1.liveCwd = '/home/dev/client-manager';
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(tab1, 0), 'client-manager');

  // Manual mode never auto-renames tabs without customTitle
  h.setState({ currentTabNamingMode: 'manual' });
  assert.strictEqual(h.deriveWorkspaceTabDisplayTitle(tab1, 0), 'Terminales');
  h.workspaceTabs[1].customTitle = false;
  h.workspaceTabs[1].title = '';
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

  // 1-branch idle project (`org/web` with only `main`): hidden in default 'active' feed so feed stays clean,
  // but immediately visible when selected in project dropdown OR searched by project name!
  const bIdleOnlyDefault = {
    itemKey: 'gh:org/web#main',
    repo: 'web',
    repoFullName: 'org/web',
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
  h.ghState.projects = [
    { fullName: 'org/sietea', name: 'sietea', owner: 'org', openBranchCount: 1 },
    { fullName: 'org/dashboard', name: 'dashboard', owner: 'org', openBranchCount: 1 },
    { fullName: 'org/web', name: 'web', owner: 'org', openBranchCount: 0 }
  ];
  h.ghState.branches.push(bIdleOnlyDefault);
  h.ghState.projectFilter = 'all';
  h.ghState.prFilter = 'active';
  assert.strictEqual(
    h.getFilteredGitHubBranches().some((b) => b.repoFullName === 'org/web'),
    false
  );
  h.ghState.projectFilter = 'org/web';
  assert.deepStrictEqual(
    h.getFilteredGitHubBranches().map((b) => b.itemKey),
    ['gh:org/web#main']
  );
  h.ghState.projectFilter = 'all';
  h.setSearch('web');
  assert.deepStrictEqual(
    h.getFilteredGitHubBranches().map((b) => b.itemKey),
    ['gh:org/web#main']
  );
  h.setSearch('');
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

test('full app.js boots end-to-end in native WebView mode and spawns root terminal without ReferenceError', () => {
  const vm = require('node:vm');

  function makeMockElement(tag = 'div', id = '') {
    const attrs = new Map();
    const classes = new Set();
    const listeners = new Map();
    const children = [];
    const el = {
      tagName: String(tag || 'div').toUpperCase(),
      id,
      hidden: id === 'mdv-modal' || id === 'mdv-settings-popover' || id === 'mdv-mini-browser' || id === 'mdv-side-dock-slot',
      value: '',
      textContent: '',
      innerHTML: '',
      disabled: false,
      checked: false,
      options: [],
      selectedIndex: 0,
      clientWidth: 720,
      clientHeight: 820,
      offsetWidth: 720,
      offsetHeight: 820,
      children,
      firstElementChild: null,
      lastElementChild: null,
      parentNode: null,
      parentElement: null,
      dataset: {},
      style: {
        setProperty(k, v) { this[k] = v; },
        removeProperty(k) { delete this[k]; },
        getPropertyValue(k) { return this[k] || ''; }
      },
      classList: {
        add(...cs) { cs.forEach((c) => c && classes.add(c)); },
        remove(...cs) { cs.forEach((c) => classes.delete(c)); },
        toggle(c, force) {
          const next = force === undefined ? !classes.has(c) : Boolean(force);
          if (next) classes.add(c);
          else classes.delete(c);
          return next;
        },
        contains(c) { return classes.has(c); }
      },
      setAttribute(k, v) { attrs.set(k, String(v)); },
      getAttribute(k) { return attrs.has(k) ? attrs.get(k) : null; },
      hasAttribute(k) { return attrs.has(k); },
      removeAttribute(k) { attrs.delete(k); },
      appendChild(child) {
        if (child && typeof child === 'object') {
          child.parentElement = el;
          child.parentNode = el;
          children.push(child);
          el.firstElementChild = children[0] || null;
          el.lastElementChild = children[children.length - 1] || null;
        }
        return child;
      },
      append(...nodes) { nodes.forEach((n) => this.appendChild(n)); },
      prepend(...nodes) { nodes.forEach((n) => this.appendChild(n)); },
      after() {},
      before() {},
      insertAdjacentElement(_pos, node) { return node; },
      insertAdjacentHTML() {},
      insertBefore(child) { return this.appendChild(child); },
      replaceWith() {},
      remove() {},
      focus() {},
      blur() {},
      select() {},
      click() {
        const list = listeners.get('click') || [];
        list.forEach((fn) => fn({
          preventDefault() {},
          stopPropagation() {},
          target: el
        }));
      },
      matches() { return false; },
      closest() { return null; },
      querySelector(sel) {
        if (sel === '.mdv-mb-topbar') return makeMockElement('div');
        return makeMockElement('div');
      },
      querySelectorAll() { return []; },
      getBoundingClientRect() {
        return { left: 980, top: 600, right: 1400, bottom: 870, width: 420, height: 270 };
      },
      addEventListener(type, fn) {
        if (!listeners.has(type)) listeners.set(type, []);
        listeners.get(type).push(fn);
      },
      removeEventListener() {},
      scrollIntoView() {},
      setPointerCapture() {},
      releasePointerCapture() {},
      contains() { return false; }
    };
    return el;
  }

  const elementsById = new Map();
  const getEl = (id) => {
    if (!elementsById.has(id)) {
      elementsById.set(id, makeMockElement('div', id));
    }
    return elementsById.get(id);
  };

  const ipcMessages = [];
  const wsUrls = [];
  const storage = new Map([
    ['mdv-mini-browser', '1'],
    ['mdv-mb-docked', '1'],
    ['mdv-mb-last-input', 'https://youtu.be/jfKfPfyJRdk']
  ]);

  const docObj = {
    title: 'mdv',
    visibilityState: 'visible',
    activeElement: null,
    fullscreenElement: null,
    documentElement: makeMockElement('html'),
    head: makeMockElement('head'),
    body: makeMockElement('body'),
    getElementById(id) { return getEl(id); },
    createElement(tag) { return makeMockElement(tag); },
    createDocumentFragment() { return makeMockElement('fragment'); },
    querySelector() { return null; },
    querySelectorAll() { return []; },
    addEventListener() {},
    removeEventListener() {}
  };

  class MockTerminal {
    constructor() {
      this.textarea = makeMockElement('textarea');
      this.element = null;
      this.cols = 90;
      this.rows = 26;
      this.options = {};
      this.unicode = { activeVersion: '11' };
      this.buffer = {
        active: {
          type: 'normal',
          viewportY: 0,
          baseY: 0,
          cursorY: 0,
          cursorX: 0,
          length: 26,
          getLine: () => ({ isWrapped: false, translateToString: () => '' })
        }
      };
    }
    loadAddon() {}
    open() { this.element = makeMockElement('div'); }
    focus() {}
    blur() {}
    write(_d, cb) { if (typeof cb === 'function') cb(); }
    clear() {}
    reset() {}
    refresh() {}
    resize(c, r) { this.cols = c; this.rows = r; }
    hasSelection() { return false; }
    getSelection() { return ''; }
    clearSelection() {}
    select() {}
    scrollLines() {}
    scrollToBottom() {}
    scrollToLine() {}
    attachCustomKeyEventHandler() {}
    onData() { return { dispose() {} }; }
    onResize() { return { dispose() {} }; }
    onTitleChange() { return { dispose() {} }; }
    onScroll() { return { dispose() {} }; }
    onSelectionChange() { return { dispose() {} }; }
    registerDecoration() { return { onRender() {}, dispose() {} }; }
    dispose() {}
  }

  class MockFitAddon {
    fit() {}
    proposeDimensions() { return { cols: 90, rows: 26 }; }
  }

  class MockWebSocket {
    constructor(url) {
      wsUrls.push(url);
      this.url = url;
      this.readyState = 1;
    }
    send() {}
    close() {}
    addEventListener() {}
    removeEventListener() {}
  }
  MockWebSocket.OPEN = 1;
  MockWebSocket.CONNECTING = 0;

  const sandbox = {
    console,
    URL,
    URLSearchParams,
    TextEncoder,
    TextDecoder,
    Uint8Array,
    ArrayBuffer,
    DataView,
    Set,
    Map,
    WeakMap,
    WeakSet,
    Promise,
    JSON,
    Math,
    Date,
    RegExp,
    Number,
    String,
    Boolean,
    Array,
    Object,
    Error,
    TypeError,
    ReferenceError,
    SyntaxError,
    encodeURIComponent,
    decodeURIComponent,
    parseInt,
    parseFloat,
    isNaN,
    isFinite,
    setTimeout: () => 1,
    clearTimeout: () => {},
    setInterval: () => 1,
    clearInterval: () => {},
    requestAnimationFrame: (fn) => { fn(0); return 1; },
    cancelAnimationFrame: () => {},
    queueMicrotask: () => {},
    performance: { now: () => 100 },
    navigator: {
      platform: 'Win32',
      userAgent: 'Mozilla/5.0 Chrome/131.0.0.0',
      clipboard: { writeText: () => Promise.resolve(), readText: () => Promise.resolve('') }
    },
    location: {
      protocol: 'http:',
      host: '127.0.0.1:41234',
      hostname: '127.0.0.1',
      origin: 'http://127.0.0.1:41234',
      href: 'http://127.0.0.1:41234/',
      reload() {}
    },
    screen: { availWidth: 1920, availHeight: 1080, availLeft: 0, availTop: 0 },
    innerWidth: 1440,
    innerHeight: 900,
    outerWidth: 1440,
    outerHeight: 900,
    devicePixelRatio: 1.25,
    localStorage: {
      getItem: (k) => (storage.has(k) ? storage.get(k) : null),
      setItem: (k, v) => storage.set(k, String(v)),
      removeItem: (k) => storage.delete(k)
    },
    sessionStorage: {
      getItem: () => null,
      setItem: () => {},
      removeItem: () => {}
    },
    fetch: () => Promise.resolve({
      ok: true,
      status: 200,
      json: () => Promise.resolve({ ok: true, results: [] }),
      text: () => Promise.resolve('')
    }),
    WebSocket: MockWebSocket,
    EventSource: class { close() {} addEventListener() {} },
    MutationObserver: class { observe() {} disconnect() {} },
    ResizeObserver: class { observe() {} disconnect() {} },
    IntersectionObserver: class { observe() {} disconnect() {} },
    AbortController: class { constructor() { this.signal = {}; } abort() {} },
    CustomEvent: class { constructor(t, o) { this.type = t; this.detail = o?.detail; } },
    Event: class { constructor(t) { this.type = t; } },
    AudioContext: class {},
    Notification: { permission: 'denied' },
    CSS: { escape: (s) => String(s) },
    getComputedStyle: () => ({ getPropertyValue: () => '' }),
    matchMedia: () => ({ matches: false, addEventListener() {}, removeEventListener() {} }),
    moveTo() {},
    resizeTo() {},
    open() {},
    addEventListener() {},
    removeEventListener() {},
    dispatchEvent() {},
    focus() {},
    blur() {},
    Terminal: MockTerminal,
    FitAddon: { FitAddon: MockFitAddon },
    OverlayScrollbarsGlobal: null,
    hljs: null,
    mermaid: null,
    fzf: null,
    document: docObj,
    __MDV_NATIVE_WIN__: true,
    __MDV_NATIVE_MINI_WEBVIEW__: true,
    __MDV_CLIPBOARD_READY__: true,
    __MDV_INITIAL__: {
      platform: 'windows',
      appVersion: '2.11.2',
      defaultTheme: 'tokyo',
      defaultUiScale: 100,
      defaultFontPt: 11,
      defaultTermFont: 'cascadia',
      defaultMusicWidget: false,
      defaultMiniBrowser: true,
      dirMode: true,
      currentFile: '',
      splitFile: '',
      livePtySessions: [],
      savedWorkspaceState: null
    },
    ipc: {
      postMessage(msg) {
        ipcMessages.push(String(msg));
      }
    }
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  sandbox.self = sandbox;

  // Execute the entire 22,000+ line app.js IIFE end-to-end!
  vm.runInNewContext(src, sandbox, { filename: 'assets/app.js' });

  // 1) Root terminal PTY WebSocket MUST have booted!
  assert.ok(
    wsUrls.some((u) => u.includes('/ws/pty')),
    `Expected root terminal PTY WebSocket to boot, got: ${JSON.stringify(wsUrls)}`
  );

  // 2) Native Mini Browser MUST have sent initial bounds & YouTube direct watch navigation!
  assert.ok(
    ipcMessages.some((m) => m.startsWith('mb:bounds:1,0,')),
    `Expected mb:bounds IPC, got: ${JSON.stringify(ipcMessages)}`
  );
  assert.ok(
    ipcMessages.some((m) => m === 'mb:nav:1:https://www.youtube.com/watch?v=jfKfPfyJRdk'),
    `Expected mb:nav direct YouTube watch IPC, got: ${JSON.stringify(ipcMessages)}`
  );

  // 3) Exercise native child callbacks & dock/borderless/minimize buttons without throwing!
  sandbox.__mdvOnMiniChildTopHover();
  sandbox.__mdvOnMiniChildMeta({
    url: 'https://www.youtube.com/watch?v=dQw4w9WgXcQ',
    title: 'Never Gonna Give You Up - YouTube'
  });
  sandbox.__mdvOnMiniChildFullscreen(true);
  sandbox.__mdvOnMiniChildEscape();
  getEl('mdv-mb-dock-btn').click();
  getEl('mdv-mb-borderless-btn').click();
  getEl('mdv-mb-min-btn').click();
  getEl('mdv-mb-restore-pill').click();

  // 4) Also verify clean default cold boot (empty localStorage, defaultMiniBrowser: false)
  storage.clear();
  wsUrls.length = 0;
  ipcMessages.length = 0;
  sandbox.__MDV_INITIAL__.defaultMiniBrowser = false;
  vm.runInNewContext(src, sandbox, { filename: 'assets/app.js' });
  assert.ok(
    wsUrls.some((u) => u.includes('/ws/pty')),
    'Expected root terminal PTY WebSocket to boot on cold default startup'
  );
  // Toggle Mini Browser ON from settings button, dock, undock, and close
  getEl('mdv-toggle-mini-browser').click();
  getEl('mdv-mb-dock-btn').click();
  getEl('mdv-mb-close-btn').click();
});

test('attachFastCanvasRenderer preserves Glyph Sprite Atlas across resizes/repaints and rebuilds on DPR or fontSize change', () => {
  const fnStart = src.indexOf('function attachFastCanvasRenderer(term)');
  const fnEnd = src.indexOf('function searchTerminalBuffer(buf, query');
  assert.ok(fnStart > 0 && fnEnd > fnStart, 'Expected attachFastCanvasRenderer in assets/app.js');

  let fillTextCalls = 0;
  let drawImageCalls = 0;
  let measureTextCalls = 0;
  const createdCanvases = [];
  const winMock = { devicePixelRatio: 2 };

  function makeMockCanvas() {
    const listeners = new Map();
    const ctx = {
      font: '',
      fillStyle: '',
      strokeStyle: '',
      lineWidth: 1,
      globalAlpha: 1,
      textBaseline: 'alphabetic',
      imageSmoothingEnabled: true,
      fillRect() {},
      strokeRect() {},
      save() {},
      restore() {},
      beginPath() {},
      rect() {},
      clip() {},
      measureText() {
        measureTextCalls++;
        const pxMatch = /(\d+(?:\.\d+)?)px/.exec(this.font);
        const px = pxMatch ? Number(pxMatch[1]) : 14;
        return {
          width: px * 0.62,
          fontBoundingBoxAscent: px * 0.85,
          fontBoundingBoxDescent: px * 0.22
        };
      },
      fillText() {
        fillTextCalls++;
      },
      drawImage() {
        drawImageCalls++;
      }
    };
    const c = {
      width: 0,
      height: 0,
      className: '',
      style: {},
      setAttribute() {},
      getContext() { return ctx; },
      addEventListener(t, fn) { listeners.set(t, fn); },
      removeEventListener(t) { listeners.delete(t); },
      remove() {},
      _ctx: ctx,
      _listeners: listeners
    };
    createdCanvases.push(c);
    return c;
  }

  const docMock = {
    createElement(tag) {
      if (tag === 'canvas') return makeMockCanvas();
      return { style: {}, appendChild() {}, setAttribute() {}, remove() {} };
    }
  };

  const attachFastCanvasRenderer = new Function(
    'window',
    'document',
    'setInterval',
    'clearInterval',
    `${src.slice(fnStart, fnEnd)}; return attachFastCanvasRenderer;`
  )(winMock, docMock, () => 1, () => {});

  class FakeCell {
    constructor() {
      this._ch = ' ';
    }
    getWidth() { return 1; }
    isInvisible() { return false; }
    getChars() { return this._ch; }
    getBgColorMode() { return 0; }
    getFgColorMode() { return 0; }
    getBgColor() { return 0; }
    getFgColor() { return 0; }
    isInverse() { return false; }
    isBold() { return false; }
    isItalic() { return false; }
    isDim() { return false; }
    isUnderline() { return false; }
    isStrikethrough() { return false; }
    isOverline() { return false; }
  }

  const lineText = 'claude --resume "session-macos"';
  const fakeLine = {
    loadCell(col, cell) {
      cell._ch = col < lineText.length ? lineText[col] : ' ';
    }
  };
  let optionChangeCb = null;
  const bufferService = {
    cols: 80,
    rows: 24,
    buffer: {
      ybase: 0,
      ydisp: 0,
      y: 0,
      x: 0,
      _nullCell: new FakeCell(),
      lines: { get: (r) => (r === 0 ? fakeLine : null) }
    }
  };
  const optionsService = {
    rawOptions: {
      fontSize: 14,
      fontFamily: 'Menlo, monospace',
      fontWeight: 'normal',
      fontWeightBold: 'bold',
      lineHeight: 1.16,
      letterSpacing: 0,
      cursorBlink: false
    },
    onOptionChange(fn) {
      optionChangeCb = fn;
      return { dispose() {} };
    }
  };
  const renderService = {
    _isPaused: true,
    _needsFullRefresh: true,
    _registerIntersectionObserver() { throw new Error('Should be neutralized'); },
    _handleIntersectionChange() { throw new Error('Should be neutralized'); },
    setRenderer(r) { this._renderer = r; }
  };
  const screenElement = {
    style: {},
    children: [],
    appendChild(c) { this.children.push(c); }
  };
  const term = {
    _core: {
      _renderService: renderService,
      screenElement,
      _bufferService: bufferService,
      _charSizeService: { width: 9, height: 18 },
      optionsService,
      _coreService: { isCursorHidden: false, isCursorInitialized: true },
      _coreBrowserService: { dpr: 2, isFocused: true },
      _themeService: {
        colors: {
          background: { css: '#1a1b26' },
          foreground: { css: '#c0caf5' },
          cursor: { css: '#7aa2f7' },
          cursorAccent: { css: '#1a1b26' },
          ansi: []
        },
        onChangeColors() { return { dispose() {} }; }
      }
    }
  };

  const renderer = attachFastCanvasRenderer(term);
  assert.ok(renderer, 'Expected fastRenderer instance');
  assert.strictEqual(term._mdvFastRenderer, renderer);
  assert.strictEqual(renderService._isPaused, false, 'Should wake paused RenderService immediately');
  assert.strictEqual(renderService._needsFullRefresh, false);

  // Initial paint populates the Glyph Sprite Atlas
  renderer.paintViewport();
  const warmGlyphCount = renderer.getAtlasGlyphCount();
  assert.ok(warmGlyphCount >= 10, `Expected warm glyph atlas >= 10 glyphs, got ${warmGlyphCount}`);
  const warmFillCalls = fillTextCalls;
  const warmMeasureCalls = measureTextCalls;
  assert.ok(warmFillCalls >= 10);

  // Resize terminal grid (80x24 -> 132x40) + forceRepaint + paintViewport:
  // Glyph Sprite Atlas MUST be preserved with ZERO new fillText or measureText calls!
  bufferService.cols = 132;
  bufferService.rows = 40;
  renderer.handleResize();
  renderer.forceRepaint();
  renderService._isPaused = true;
  renderService._needsFullRefresh = true;
  renderer.paintViewport();

  assert.strictEqual(renderService._isPaused, false);
  assert.strictEqual(renderService._needsFullRefresh, false);
  assert.strictEqual(
    renderer.getAtlasGlyphCount(),
    warmGlyphCount,
    'Glyph Sprite Atlas must NOT be wiped on cols/rows resize or forceRepaint'
  );
  assert.strictEqual(
    fillTextCalls,
    warmFillCalls,
    'Resizing/repainting with warm atlas must perform 0 slow fillText rasterizations'
  );
  assert.strictEqual(
    measureTextCalls,
    warmMeasureCalls,
    'Resizing/repainting with unchanged font & DPR must perform 0 measureText calls'
  );
  assert.ok(drawImageCalls > warmGlyphCount * 2, 'Expected fast drawImage sprite blits');
  const mainCanvas = createdCanvases[0];
  assert.strictEqual(mainCanvas._ctx.imageSmoothingEnabled, false, 'Canvas resize must keep imageSmoothingEnabled=false');

  // Moving window from Retina (dpr=2) to external display (dpr=1) MUST rebuild metrics & re-rasterize cleanly
  const prevCanvasW = mainCanvas.width;
  winMock.devicePixelRatio = 1;
  assert.strictEqual(renderer.needsCanvasSync(), true);
  renderer.paintViewport();
  assert.ok(mainCanvas.width < prevCanvasW, 'Canvas device width must shrink when moving from 2x Retina to 1x');
  assert.ok(fillTextCalls > warmFillCalls, 'DPR change must re-rasterize glyphs at new pixel ratio');

  // Changing fontSize MUST also rebuild font metrics
  const fillBeforeFontChange = fillTextCalls;
  optionsService.rawOptions.fontSize = 16;
  optionChangeCb('fontSize');
  assert.ok(fillTextCalls > fillBeforeFontChange, 'fontSize change must rebuild atlas at new font size');

  // Verify 1024x1024 VRAM-friendly atlas, releaseGpuMemory() when hidden, and contextlost error logging
  const atlasCanvas = createdCanvases[1];
  assert.strictEqual(atlasCanvas.width, 1024);
  assert.strictEqual(atlasCanvas.height, 1024);

  renderer.releaseGpuMemory();
  assert.strictEqual(mainCanvas.width, 1);
  assert.strictEqual(mainCanvas.height, 1);
  assert.strictEqual(atlasCanvas.width, 1);
  assert.strictEqual(atlasCanvas.height, 1);
  assert.strictEqual(renderer.getAtlasGlyphCount(), 0);
  assert.strictEqual(renderer.needsCanvasSync(), true);

  renderer.paintViewport();
  assert.strictEqual(atlasCanvas.width, 1024);
  assert.strictEqual(atlasCanvas.height, 1024);
  assert.ok(mainCanvas.width > 100);
  assert.ok(renderer.getAtlasGlyphCount() >= 10);

  const loggedCanvasErrors = [];
  winMock.__mdvLogClientError = (cat, msg, details, level) => {
    loggedCanvasErrors.push({ cat, msg, details, level });
  };
  mainCanvas._listeners.get('contextlost')?.({ target: mainCanvas, preventDefault() {} });
  mainCanvas._listeners.get('contextrestored')?.({ target: mainCanvas });
  assert.strictEqual(loggedCanvasErrors.length, 2);
  assert.strictEqual(loggedCanvasErrors[0].cat, 'CANVAS_CONTEXT_LOST');
  assert.strictEqual(loggedCanvasErrors[1].cat, 'CANVAS_CONTEXT_RESTORED');
  assert.ok(renderer.getAtlasGlyphCount() >= 10, 'contextrestored must re-rasterize viewport immediately');

  renderer.dispose();
});

test('full app.js boots cleanly on macOS native mode, handles Space/focus restore, Option+Enter, CONNECTING unpause race, and split pointercancel', () => {
  const vm = require('node:vm');

  function makeMockElement(tag = 'div', id = '') {
    const attrs = new Map();
    const classes = new Set();
    const listeners = new Map();
    const children = [];
    const el = {
      tagName: String(tag || 'div').toUpperCase(),
      id,
      isConnected: true,
      hidden:
        id === 'mdv-modal' ||
        id === 'mdv-settings-popover' ||
        id === 'mdv-mini-browser' ||
        id === 'mdv-side-dock-slot',
      value: '',
      textContent: '',
      innerHTML: '',
      disabled: false,
      checked: false,
      options: [],
      selectedIndex: 0,
      clientWidth: 840,
      clientHeight: 760,
      offsetWidth: 840,
      offsetHeight: 760,
      children,
      firstElementChild: null,
      lastElementChild: null,
      parentNode: null,
      parentElement: null,
      dataset: {},
      style: {
        setProperty(k, v) { this[k] = v; },
        removeProperty(k) { delete this[k]; },
        getPropertyValue(k) { return this[k] || ''; }
      },
      classList: {
        add(...cs) { cs.forEach((c) => c && classes.add(c)); },
        remove(...cs) { cs.forEach((c) => classes.delete(c)); },
        toggle(c, force) {
          const next = force === undefined ? !classes.has(c) : Boolean(force);
          if (next) classes.add(c);
          else classes.delete(c);
          return next;
        },
        contains(c) { return classes.has(c); }
      },
      setAttribute(k, v) { attrs.set(k, String(v)); },
      getAttribute(k) { return attrs.has(k) ? attrs.get(k) : null; },
      hasAttribute(k) { return attrs.has(k); },
      removeAttribute(k) { attrs.delete(k); },
      appendChild(child) {
        if (child && typeof child === 'object') {
          child.parentElement = el;
          child.parentNode = el;
          child.isConnected = true;
          children.push(child);
          el.firstElementChild = children[0] || null;
          el.lastElementChild = children[children.length - 1] || null;
        }
        return child;
      },
      append(...nodes) { nodes.forEach((n) => this.appendChild(n)); },
      prepend(...nodes) { nodes.forEach((n) => this.appendChild(n)); },
      after() {},
      before() {},
      insertAdjacentElement(_pos, node) { return node; },
      insertAdjacentHTML() {},
      insertBefore(child) { return this.appendChild(child); },
      replaceWith() {},
      remove() {},
      focus() {},
      blur() {},
      select() {},
      click() {
        (listeners.get('click') || []).forEach((fn) =>
          fn({ preventDefault() {}, stopPropagation() {}, target: el })
        );
      },
      dispatchMockEvent(type, extra = {}) {
        (listeners.get(type) || []).forEach((fn) =>
          fn({
            type,
            pointerId: 1,
            clientX: 700,
            clientY: 400,
            preventDefault() {},
            stopPropagation() {},
            target: el,
            ...extra
          })
        );
      },
      matches() { return false; },
      closest(sel) {
        if (sel === '[data-ws-tab]' && attrs.has('data-ws-tab')) return el;
        return null;
      },
      querySelector() { return makeMockElement('div'); },
      querySelectorAll() { return []; },
      getBoundingClientRect() {
        return { left: 0, top: 0, right: 840, bottom: 760, width: 840, height: 760 };
      },
      addEventListener(type, fn) {
        if (!listeners.has(type)) listeners.set(type, []);
        listeners.get(type).push(fn);
      },
      removeEventListener(type, fn) {
        const arr = listeners.get(type);
        if (arr) {
          const idx = arr.indexOf(fn);
          if (idx >= 0) arr.splice(idx, 1);
        }
      },
      scrollIntoView() {},
      setPointerCapture() {},
      releasePointerCapture() {},
      contains() { return true; }
    };
    return el;
  }

  const elementsById = new Map();
  const getEl = (id) => {
    if (!elementsById.has(id)) elementsById.set(id, makeMockElement('div', id));
    return elementsById.get(id);
  };

  const createdTerminals = [];
  const createdSockets = [];
  const resizeObservers = [];
  const winListeners = new Map();
  const storage = new Map();

  class MockMacTerminal {
    constructor() {
      this.textarea = makeMockElement('textarea');
      this.element = null;
      this.cols = 80;
      this.rows = 24;
      this.options = {};
      this.keyHandler = null;
      this.dataListeners = [];
      this.resizeCount = 0;
      this.buffer = {
        active: {
          type: 'normal',
          viewportY: 0,
          baseY: 0,
          cursorY: 0,
          cursorX: 0,
          length: 24,
          getLine: () => ({ isWrapped: false, translateToString: () => '' })
        }
      };
      createdTerminals.push(this);
    }
    loadAddon(addon) { this._fitAddon = addon; addon._term = this; }
    open() { this.element = makeMockElement('div'); }
    focus() {}
    blur() {}
    write(_d, cb) { if (typeof cb === 'function') cb(); }
    clear() {}
    reset() {}
    refresh() {}
    resize(c, r) {
      this.cols = c;
      this.rows = r;
      this.resizeCount++;
    }
    hasSelection() { return false; }
    getSelection() { return ''; }
    clearSelection() {}
    select() {}
    scrollLines() {}
    scrollToBottom() {}
    scrollToLine() {}
    attachCustomKeyEventHandler(fn) { this.keyHandler = fn; }
    onData(fn) {
      this.dataListeners.push(fn);
      return { dispose() {} };
    }
    onResize() { return { dispose() {} }; }
    onTitleChange() { return { dispose() {} }; }
    onScroll() { return { dispose() {} }; }
    onSelectionChange() { return { dispose() {} }; }
    registerLinkProvider() { return { dispose() {} }; }
    registerDecoration() { return { onRender() {}, dispose() {} }; }
    dispose() {}
  }

  class MockFitAddon {
    fit() {
      if (this._term) {
        this._term.resize(96, 30);
      }
    }
  }

  class MockConnectingWebSocket {
    constructor(url) {
      this.url = url;
      // Keep background tab socket in CONNECTING (0) to test the unpause race!
      this.readyState = url.includes('paused=1') ? 0 : 1;
      this.sent = [];
      createdSockets.push(this);
    }
    send(payload) {
      this.sent.push(payload);
    }
    close() {
      this.readyState = 3;
    }
    addEventListener() {}
    removeEventListener() {}
  }
  MockConnectingWebSocket.CONNECTING = 0;
  MockConnectingWebSocket.OPEN = 1;
  MockConnectingWebSocket.CLOSING = 2;
  MockConnectingWebSocket.CLOSED = 3;

  const docObj = {
    title: 'mdv',
    visibilityState: 'visible',
    activeElement: null,
    fullscreenElement: null,
    fonts: {
      load: () => Promise.resolve([]),
      ready: Promise.resolve()
    },
    documentElement: makeMockElement('html'),
    head: makeMockElement('head'),
    body: makeMockElement('body'),
    getElementById(id) { return getEl(id); },
    createElement(tag) { return makeMockElement(tag); },
    createDocumentFragment() { return makeMockElement('fragment'); },
    querySelector() { return null; },
    querySelectorAll() { return []; },
    addEventListener() {},
    removeEventListener() {}
  };

  const sandbox = {
    console,
    URL,
    URLSearchParams,
    TextEncoder,
    TextDecoder,
    Uint8Array,
    ArrayBuffer,
    DataView,
    Set,
    Map,
    WeakMap,
    WeakSet,
    Promise,
    JSON,
    Math,
    Date,
    RegExp,
    Number,
    String,
    Boolean,
    Array,
    Object,
    Error,
    TypeError,
    ReferenceError,
    SyntaxError,
    encodeURIComponent,
    decodeURIComponent,
    parseInt,
    parseFloat,
    isNaN,
    isFinite,
    setTimeout: () => 1,
    clearTimeout: () => {},
    setInterval: () => 1,
    clearInterval: () => {},
    requestAnimationFrame: (fn) => { fn(0); return 1; },
    cancelAnimationFrame: () => {},
    queueMicrotask: (fn) => fn(),
    performance: { now: () => 100 },
    navigator: {
      platform: 'MacIntel',
      userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_7) AppleWebKit/605.1.15',
      clipboard: { writeText: () => Promise.resolve(), readText: () => Promise.resolve('hola mac') }
    },
    location: {
      protocol: 'http:',
      host: '127.0.0.1:41235',
      hostname: '127.0.0.1',
      origin: 'http://127.0.0.1:41235',
      href: 'http://127.0.0.1:41235/',
      reload() {}
    },
    screen: { availWidth: 1728, availHeight: 1117, availLeft: 0, availTop: 0 },
    innerWidth: 1440,
    innerHeight: 900,
    outerWidth: 1440,
    outerHeight: 900,
    devicePixelRatio: 2,
    localStorage: {
      getItem: (k) => (storage.has(k) ? storage.get(k) : null),
      setItem: (k, v) => storage.set(k, String(v)),
      removeItem: (k) => storage.delete(k)
    },
    sessionStorage: { getItem: () => null, setItem: () => {}, removeItem: () => {} },
    fetch: () =>
      Promise.resolve({
        ok: true,
        status: 200,
        json: () => Promise.resolve({ ok: true, results: [] }),
        text: () => Promise.resolve('')
      }),
    WebSocket: MockConnectingWebSocket,
    EventSource: class { close() {} addEventListener() {} },
    MutationObserver: class { observe() {} disconnect() {} },
    ResizeObserver: class {
      constructor(cb) {
        this.cb = cb;
        resizeObservers.push(this);
      }
      observe() {}
      disconnect() {}
    },
    IntersectionObserver: class { observe() {} disconnect() {} },
    AbortController: class { constructor() { this.signal = {}; } abort() {} },
    CustomEvent: class { constructor(t, o) { this.type = t; this.detail = o?.detail; } },
    Event: class { constructor(t) { this.type = t; } },
    AudioContext: class {},
    Notification: { permission: 'denied' },
    CSS: { escape: (s) => String(s) },
    getComputedStyle: () => ({ getPropertyValue: () => '' }),
    matchMedia: () => ({ matches: false, addEventListener() {}, removeEventListener() {} }),
    moveTo() {},
    resizeTo() {},
    open() {},
    addEventListener(type, fn) {
      if (!winListeners.has(type)) winListeners.set(type, []);
      winListeners.get(type).push(fn);
    },
    removeEventListener() {},
    dispatchEvent() {},
    focus() {},
    blur() {},
    Terminal: MockMacTerminal,
    FitAddon: { FitAddon: MockFitAddon },
    OverlayScrollbarsGlobal: null,
    hljs: null,
    mermaid: null,
    fzf: null,
    document: docObj,
    __MDV_NATIVE_MAC__: true,
    __MDV_NATIVE_MINI_WEBVIEW__: true,
    __MDV_CLIPBOARD_READY__: true,
    __MDV_INITIAL__: {
      platform: 'macos',
      appVersion: '2.11.3',
      defaultTheme: 'tokyo',
      defaultUiScale: 100,
      defaultFontPt: 11,
      defaultTermFont: 'monospace',
      defaultMusicWidget: false,
      defaultMiniBrowser: false,
      dirMode: true,
      currentFile: '',
      splitFile: '',
      livePtySessions: ['term-1', 'term-2'],
      savedWorkspaceState: {
        version: 4,
        activeTabId: 'tab-1',
        tabs: [
          {
            id: 'tab-1',
            title: 'Principal',
            customTitle: true,
            focusedTermPaneId: 'term-1',
            termTree: { type: 'pane', id: 'term-1', cwd: '/Users/dev/project' }
          },
          {
            id: 'tab-2',
            title: 'Backend',
            customTitle: true,
            focusedTermPaneId: 'term-2',
            termTree: { type: 'pane', id: 'term-2', cwd: '/Users/dev/project/api' }
          }
        ],
        hiddenTerms: []
      }
    },
    ipc: { postMessage() {} }
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  sandbox.self = sandbox;

  vm.runInNewContext(src, sandbox, { filename: 'assets/app.js' });

  assert.strictEqual(createdTerminals.length, 2, 'Expected both restored macOS tabs to boot terminals');
  const ws1 = createdSockets.find((s) => s.url.includes('session_id=term-1'));
  const ws2 = createdSockets.find((s) => s.url.includes('session_id=term-2'));
  assert.ok(ws1 && ws2, 'Expected PTY WebSockets for term-1 and term-2');
  assert.ok(ws2.url.includes('paused=1'), 'Background tab term-2 should start paused');
  assert.strictEqual(ws2.readyState, 0, 'ws2 starts in CONNECTING state');

  // 1) Mark term-1 shell ready and verify macOS Option+Enter sends ESC+CR (\x1b\r)
  ws1.onmessage?.({ data: JSON.stringify({ type: 'ready', shellReady: true, hasReplay: false }) });
  const term1 = createdTerminals[0];
  assert.strictEqual(typeof term1.keyHandler, 'function');
  const keepDefault = term1.keyHandler({
    type: 'keydown',
    key: 'Enter',
    code: 'Enter',
    altKey: true,
    metaKey: false,
    ctrlKey: false,
    shiftKey: false,
    isComposing: false,
    preventDefault() {},
    stopPropagation() {}
  });
  assert.strictEqual(keepDefault, false, 'macOS Option+Enter should be handled by custom key handler');
  const sentBytes = ws1.sent.find((p) => p instanceof Uint8Array || ArrayBuffer.isView(p));
  assert.ok(sentBytes, 'Expected binary keystroke frame sent for Option+Enter');
  assert.strictEqual(new TextDecoder().decode(sentBytes), '\x1b\r');

  // 2) Switch to Tab 2 while ws2 is STILL in WebSocket.CONNECTING (readyState === 0),
  // then fire ws2.onopen() -> it MUST immediately flush {"type":"pause","paused":false}!
  const tabEl2 = makeMockElement('div');
  tabEl2.setAttribute('data-ws-tab', 'tab-2');
  const tabClickListeners = [];
  // Trigger cycleWorkspaceTab via macOS Cmd+Shift+] or click on #mdv-term-tabs
  getEl('mdv-term-tabs').dispatchMockEvent('click', { target: tabEl2 });
  assert.strictEqual(ws2.sent.length, 0, 'Cannot send while still CONNECTING');
  ws2.readyState = 1;
  ws2.onopen?.();
  assert.ok(
    ws2.sent.some((m) => typeof m === 'string' && m.includes('"type":"pause"') && m.includes('"paused":false')),
    `Expected CONNECTING->OPEN socket to flush pause:false immediately, got: ${JSON.stringify(ws2.sent)}`
  );

  // 3) Exercise macOS native window focus / Space switch & Dock restore without errors
  sandbox.__mdvOnNativeWindowRestore(false);
  sandbox.__mdvOnNativeWindowRestore(true);
  (winListeners.get('focus') || []).forEach((fn) => fn());

  // 4) Exercise pointerdown -> pointercancel on #mdv-zone-resizer (e.g. macOS 3-finger Mission Control swipe mid-drag)
  // and verify isDraggingSplit resets cleanly so ResizeObserver still fits terminals!
  const zoneResizer = getEl('mdv-zone-resizer');
  zoneResizer.dispatchMockEvent('pointerdown');
  assert.strictEqual(zoneResizer.classList.contains('is-dragging'), true);
  zoneResizer.dispatchMockEvent('pointercancel');
  assert.strictEqual(
    zoneResizer.classList.contains('is-dragging'),
    false,
    'pointercancel must clean up split dragging state'
  );
  const term2 = createdTerminals[1];
  const prevResizeCount = term2.resizeCount;
  term2._fitAddon.fit = () => term2.resize(110, 34);
  resizeObservers.forEach((ro) => ro.cb());
  assert.ok(
    term2.resizeCount > prevResizeCount,
    'ResizeObserver must NOT stay frozen after pointercancel on split resizer'
  );
});

test('Claude session preservation: multi-pane same-CWD disambiguation, background tabs, startup race safety, and npm run dev isolation', async () => {
  const createdSockets = [];
  const resolveRequests = [];
  const savedSnapshots = [];

  function makeClassList(initial = []) {
    const set = new Set(initial);
    return {
      add(...cls) { cls.forEach((c) => c && set.add(c)); },
      remove(...cls) { cls.forEach((c) => set.delete(c)); },
      toggle(c, force) {
        if (force === undefined) {
          if (set.has(c)) { set.delete(c); return false; }
          set.add(c); return true;
        }
        if (force) set.add(c); else set.delete(c);
        return Boolean(force);
      },
      contains(c) { return set.has(c); }
    };
  }

  function makeMockElement(tag = 'div', id = '') {
    const attrs = new Map();
    const listeners = new Map();
    const el = {
      tagName: String(tag).toUpperCase(),
      id,
      hidden: false,
      disabled: false,
      value: '',
      textContent: '',
      innerHTML: '',
      title: '',
      style: { setProperty() {}, removeProperty() {} },
      dataset: {},
      classList: makeClassList(),
      children: [],
      parentElement: null,
      parentNode: null,
      firstElementChild: null,
      isConnected: true,
      clientWidth: 900,
      clientHeight: 600,
      offsetWidth: 900,
      offsetHeight: 600,
      scrollTop: 0,
      scrollHeight: 600,
      options: [],
      setAttribute(k, v) { attrs.set(k, String(v)); },
      getAttribute(k) { return attrs.has(k) ? attrs.get(k) : null; },
      hasAttribute(k) { return attrs.has(k); },
      removeAttribute(k) { attrs.delete(k); },
      addEventListener(type, fn) {
        if (!listeners.has(type)) listeners.set(type, []);
        listeners.get(type).push(fn);
      },
      removeEventListener() {},
      appendChild(child) {
        if (child && typeof child === 'object') {
          child.parentElement = el;
          child.parentNode = el;
          el.children.push(child);
          el.firstElementChild = el.children[0] || null;
        }
        return child;
      },
      append(...nodes) { nodes.forEach((n) => el.appendChild(n)); },
      insertBefore(node) { return el.appendChild(node); },
      insertAdjacentElement(_pos, node) { return node; },
      replaceWith() {},
      replaceChildren(...nodes) { el.children = []; nodes.forEach((n) => el.appendChild(n)); },
      remove() {},
      focus() {},
      blur() {},
      select() {},
      click() {},
      contains() { return false; },
      closest() { return null; },
      matches() { return false; },
      getBoundingClientRect() {
        return { left: 0, top: 0, right: 900, bottom: 600, width: 900, height: 600 };
      },
      querySelector(sel) {
        if (sel === '.mdv-fast-canvas') return null;
        return makeMockElement('div');
      },
      querySelectorAll() { return []; }
    };
    return el;
  }

  const elementsById = new Map();
  const getEl = (id) => {
    if (!elementsById.has(id)) {
      const tag = id.endsWith('-select') ? 'select' : 'div';
      const el = makeMockElement(tag, id);
      if (
        id.includes('popover') ||
        id === 'mdv-modal' ||
        id === 'mdv-mini-browser' ||
        id === 'mdv-music-widget' ||
        id === 'mdv-search-bar'
      ) {
        el.hidden = true;
      }
      elementsById.set(id, el);
    }
    return elementsById.get(id);
  };

  class MockTerminal {
    constructor(opts = {}) {
      this.options = { ...opts };
      this.cols = 90;
      this.rows = 28;
      this.element = null;
      this.textarea = makeMockElement('textarea');
      this.buffer = {
        active: {
          type: 'normal',
          viewportY: 0,
          baseY: 0,
          cursorX: 0,
          cursorY: 0,
          length: 28,
          getNullCell: () => ({
            getWidth: () => 1,
            getChars: () => ' ',
            getCode: () => 32,
            isInvisible: () => false,
            isBgDefault: () => true,
            isFgDefault: () => true,
            isFgRGB: () => false,
            isBgRGB: () => false,
            isFgPalette: () => false,
            isBgPalette: () => false,
            isInverse: () => false,
            isBold: () => false,
            isItalic: () => false,
            isDim: () => false,
            isUnderline: () => false,
            isStrikethrough: () => false,
            getFgColor: () => 0,
            getBgColor: () => 0
          }),
          getLine: () => ({ isWrapped: false, length: 90, translateToString: () => '' })
        }
      };
    }
    loadAddon() {}
    open(parent) { this.element = parent || makeMockElement('div'); }
    write(data, cb) { if (typeof cb === 'function') cb(); }
    writeln() {}
    reset() {}
    clear() {}
    paste() {}
    focus() {}
    blur() {}
    hasSelection() { return false; }
    getSelection() { return ''; }
    clearSelection() {}
    resize(c, r) { this.cols = c; this.rows = r; }
    scrollLines() {}
    scrollToBottom() {}
    registerLinkProvider() { return { dispose() {} }; }
    attachCustomKeyEventHandler() {}
    onData() { return { dispose() {} }; }
    onTitleChange() { return { dispose() {} }; }
    onWriteParsed() { return { dispose() {} }; }
    dispose() {}
  }

  class MockFitAddon { fit() {} }

  class MockWebSocket {
    constructor(url) {
      this.url = url;
      this.readyState = 1; // OPEN
      this.sent = [];
      createdSockets.push(this);
    }
    send(payload) { this.sent.push(payload); }
    close() { this.readyState = 3; }
  }
  MockWebSocket.CONNECTING = 0;
  MockWebSocket.OPEN = 1;
  MockWebSocket.CLOSING = 2;
  MockWebSocket.CLOSED = 3;

  // Fake backend session index with 3 distinct sessions in the SAME `/Users/dev/Fintree` CWD:
  const backendSessions = [
    {
      sid: '11111111-1111-1111-1111-111111111111',
      cwd: '/Users/dev/Fintree',
      taskCode: 'DEV-101',
      updatedAt: 3000
    },
    {
      sid: '22222222-2222-2222-2222-222222222222',
      cwd: '/Users/dev/Fintree',
      taskCode: '',
      updatedAt: 2000
    },
    {
      sid: '33333333-3333-3333-3333-333333333333',
      cwd: '/Users/dev/Fintree',
      taskCode: 'DEV-202',
      updatedAt: 1000
    }
  ];

  const pendingTimers = [];
  const sandbox = {
    console,
    Date,
    Math,
    JSON,
    Promise,
    Set,
    Map,
    WeakMap,
    Array,
    Object,
    String,
    Number,
    Boolean,
    RegExp,
    Error,
    Uint8Array,
    Uint32Array,
    ArrayBuffer,
    DataView,
    TextEncoder,
    TextDecoder,
    URL,
    URLSearchParams,
     CSS: { escape: (s) => String(s) },
    devicePixelRatio: 2,
    innerWidth: 1440,
    innerHeight: 900,
    outerWidth: 1440,
    outerHeight: 900,
    screen: { availWidth: 1440, availHeight: 900, availLeft: 0, availTop: 0 },
    performance: { now: () => Date.now() },
    location: {
      protocol: 'http:',
      host: '127.0.0.1:43210',
      origin: 'http://127.0.0.1:43210',
      pathname: '/',
      search: '',
      hash: '',
      href: 'http://127.0.0.1:43210/',
      reload() {}
    },
    history: { pushState() {}, replaceState() {} },
    navigator: {
      platform: 'MacIntel',
      userAgent: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 14_5)',
      clipboard: { writeText: async () => {}, readText: async () => '' }
    },
    localStorage: {
      getItem: () => null,
      setItem: () => {},
      removeItem: () => {}
    },
    sessionStorage: { getItem: () => null, setItem: () => {} },
    matchMedia: () => ({ matches: false, addEventListener() {}, removeEventListener() {} }),
    requestAnimationFrame: (cb) => { cb(16); return 1; },
    cancelAnimationFrame: () => {},
    setTimeout: (cb, ms) => {
      const entry = { id: pendingTimers.length + 1, cb, ms, cleared: false };
      pendingTimers.push(entry);
      return entry.id;
    },
    clearTimeout: (id) => {
      const hit = pendingTimers.find((t) => t.id === id);
      if (hit) hit.cleared = true;
    },
    setInterval: () => 1,
    clearInterval: () => {},
    fetch: async (url, opts = {}) => {
      const u = String(url);
      if (u.includes('/api/workspace-state') && opts.method === 'POST') {
        savedSnapshots.push(JSON.parse(opts.body));
        return { ok: true, status: 200, json: async () => ({ ok: true }) };
      }
      if (u.includes('/api/clickup/resolve-claude-session')) {
        const body = JSON.parse(opts.body || '{}');
        resolveRequests.push(body);
        const excl = new Set((body.excludeSessionIds || []).map((s) => s.toLowerCase()));
        const taskCodes = new Set(
          (body.knownTasks || []).map((t) => String(t.code || '').toUpperCase()).filter(Boolean)
        );
        let match = null;
        if (taskCodes.size > 0) {
          match = backendSessions.find(
            (s) => !excl.has(s.sid.toLowerCase()) && taskCodes.has(s.taskCode)
          );
        }
        if (!match) {
          match = backendSessions.find((s) => !excl.has(s.sid.toLowerCase())) || null;
        }
        return {
          ok: true,
          status: 200,
          json: async () => ({
            ok: true,
            foundSession: Boolean(match),
            sessionId: match ? match.sid : null
          })
        };
      }
      return { ok: true, status: 200, json: async () => ({ ok: true }), text: async () => '' };
    },
    WebSocket: MockWebSocket,
    EventSource: class { close() {} addEventListener() {} },
    ResizeObserver: class { observe() {} disconnect() {} },
    MutationObserver: class { observe() {} disconnect() {} },
    IntersectionObserver: class { observe() {} disconnect() {} },
    AbortController,
    Event: class { constructor(t) { this.type = t; } },
    CustomEvent: class { constructor(t) { this.type = t; } },
    NodeFilter: { SHOW_TEXT: 4, FILTER_ACCEPT: 1, FILTER_REJECT: 2 },
    HTMLDetailsElement: class {},
    Terminal: MockTerminal,
    FitAddon: { FitAddon: MockFitAddon },
    addEventListener() {},
    removeEventListener() {},
    moveTo() {},
    resizeTo() {},
    getComputedStyle: () => ({
      paddingTop: '0',
      paddingBottom: '0',
      paddingLeft: '0',
      paddingRight: '0',
      getPropertyValue: () => ''
    }),
    document: {
      title: 'mdv',
      visibilityState: 'visible',
      hidden: false,
      activeElement: null,
      documentElement: Object.assign(makeMockElement('html'), {
        setAttribute() {},
        getAttribute: () => 'tokyo'
      }),
      body: makeMockElement('body'),
      fonts: { load: async () => [], ready: Promise.resolve() },
      getElementById: getEl,
      querySelector: () => null,
      querySelectorAll: () => [],
      createElement: (tag) => makeMockElement(tag),
      createDocumentFragment: () => makeMockElement('fragment'),
      createTextNode: (t) => ({ nodeValue: t, textContent: t }),
      createTreeWalker: () => ({ nextNode: () => null }),
      addEventListener() {},
      removeEventListener() {}
    },
    __MDV_NATIVE_MAC__: true,
    __MDV_INITIAL__: {
      appVersion: '2.11.3',
      platform: 'macos',
      workspaceDir: '/Users/dev/Fintree',
      workspaceName: 'Fintree',
      localLaunchDir: '/Users/dev/Fintree',
      dirMode: true,
      defaultTheme: 'tokyo',
      defaultZoom: 100,
      defaultUiScale: 100,
      defaultFontPt: 11,
      defaultTermFont: 'iosevka',
      savedWorkspaceState: {
        version: 2,
        activeTabId: 'tab-1',
        tabs: [
          {
            id: 'tab-1',
            title: 'Terminales',
            focusedTermPaneId: 'term-1',
            termTree: {
              type: 'split',
              direction: 'vertical',
              ratio: 0.5,
              first: {
                type: 'pane',
                id: 'term-1',
                cwd: '/Users/dev/Fintree',
                claudeActive: true,
                claudeSessionId: '11111111-1111-1111-1111-111111111111'
              },
              second: {
                type: 'pane',
                id: 'term-2',
                cwd: '/Users/dev/Fintree',
                claudeActive: true,
                claudeSessionId: ''
              }
            }
          },
          {
            id: 'tab-2',
            title: 'DEV-202',
            focusedTermPaneId: 'term-3',
            termTree: {
              type: 'pane',
              id: 'term-3',
              cwd: '/Users/dev/Fintree',
              taskMeta: { id: 'cu202', code: 'DEV-202', name: 'Fix webhook retries' },
              claudeActive: true,
              claudeSessionId: ''
            }
          }
        ],
        hiddenTerms: [
          {
            id: 'term-4',
            tabId: 'tab-1',
            cwd: '/Users/dev/Fintree',
            taskMeta: { id: 'cu404', code: 'DEV-404', name: 'Dev server' },
            claudeActive: false,
            claudeSessionId: ''
          }
        ]
      }
    },
    ipc: { postMessage() {} }
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;
  sandbox.self = sandbox;

  const vm = require('vm');
  vm.runInNewContext(src, sandbox, { filename: 'assets/app.js' });

  const ws1 = createdSockets.find((s) => s.url.includes('session_id=term-1'));
  const ws2 = createdSockets.find((s) => s.url.includes('session_id=term-2'));
  const ws3 = createdSockets.find((s) => s.url.includes('session_id=term-3'));
  const ws4 = createdSockets.find((s) => s.url.includes('session_id=term-4'));
  assert.ok(ws1 && ws2 && ws3 && ws4, 'Expected all 4 terminals across active/parked/hidden to boot');

  // Deliberately fire `ready` on term-2 and term-3 BEFORE term-1 to prove pre-seeding protects term-1's UUID!
  // Also send `claudeState: "none", claudeActive: false` on initial fresh shell boot to test startup grace!
  ws2.onmessage?.({
    data: JSON.stringify({
      type: 'ready',
      shellReady: true,
      hasReplay: false,
      claudeState: 'none',
      claudeActive: false,
      cwd: '/Users/dev/Fintree'
    })
  });
  ws3.onmessage?.({
    data: JSON.stringify({
      type: 'ready',
      shellReady: true,
      hasReplay: false,
      claudeState: 'none',
      claudeActive: false,
      cwd: '/Users/dev/Fintree'
    })
  });
  ws1.onmessage?.({
    data: JSON.stringify({
      type: 'ready',
      shellReady: true,
      hasReplay: false,
      claudeState: 'none',
      claudeActive: false,
      cwd: '/Users/dev/Fintree'
    })
  });
  ws4.onmessage?.({
    data: JSON.stringify({
      type: 'ready',
      shellReady: true,
      hasReplay: false,
      claudeState: 'none',
      claudeActive: false,
      cwd: '/Users/dev/Fintree'
    })
  });

  // Let async serialized auto-resume resolution complete AND flush any scheduled 120ms workspace save timers
  await new Promise((r) => setImmediate(r));
  await new Promise((r) => setImmediate(r));
  for (const t of [...pendingTimers]) {
    if (!t.cleared && t.ms <= 200) {
      t.cleared = true;
      t.cb();
    }
  }
  await new Promise((r) => setImmediate(r));

  const decodeSent = (ws) =>
    ws.sent
      .filter((p) => p instanceof Uint8Array || ArrayBuffer.isView(p))
      .map((p) => new TextDecoder().decode(p))
      .join('');

  assert.ok(
    decodeSent(ws1).includes('claude --resume "11111111-1111-1111-1111-111111111111"\r'),
    `term-1 must resume 1111..., got: ${JSON.stringify(decodeSent(ws1))}`
  );
  assert.ok(
    decodeSent(ws2).includes('claude --resume "22222222-2222-2222-2222-222222222222"\r'),
    `term-2 in same CWD must disambiguate to 2222... instead of colliding on --continue, got: ${JSON.stringify(decodeSent(ws2))}`
  );
  assert.ok(
    decodeSent(ws3).includes('claude --resume "33333333-3333-3333-3333-333333333333"\r'),
    `term-3 (parked Tab 2 task DEV-202) must resume its task session 3333..., got: ${JSON.stringify(decodeSent(ws3))}`
  );
  assert.strictEqual(decodeSent(ws4), '', 'term-4 (claudeActive: false) must NOT auto-run claude');

  // Simulate `npm run dev` running in term-4 (`state: 'working', claudeActive: false`):
  ws4.onmessage?.({
    data: JSON.stringify({ type: 'claude_state', state: 'working', claudeActive: false })
  });

  // Simulate Claude confirming active in term-1, term-2, term-3:
  ws1.onmessage?.({
    data: JSON.stringify({ type: 'claude_state', state: 'waiting', claudeActive: true })
  });
  ws2.onmessage?.({
    data: JSON.stringify({ type: 'claude_state', state: 'working', claudeActive: true })
  });
  ws3.onmessage?.({
    data: JSON.stringify({ type: 'claude_state', state: 'waiting', claudeActive: true })
  });

  // Trigger native close flush and inspect the persisted workspace-state snapshot
  await sandbox.__mdvFlushBeforeNativeClose();
  assert.ok(savedSnapshots.length > 0, 'Expected workspace-state to be persisted');
  const latestSnap = savedSnapshots[savedSnapshots.length - 1];

  const tab1First = latestSnap.tabs[0].termTree.first;
  const tab1Second = latestSnap.tabs[0].termTree.second;
  const tab2Root = latestSnap.tabs[1].termTree;
  const hidden4 = latestSnap.hiddenTerms.find((h) => h.id === 'term-4');

  assert.strictEqual(tab1First.claudeActive, true);
  assert.strictEqual(tab1First.claudeSessionId, '11111111-1111-1111-1111-111111111111');
  assert.strictEqual(tab1Second.claudeActive, true);
  assert.strictEqual(tab1Second.claudeSessionId, '22222222-2222-2222-2222-222222222222');
  assert.strictEqual(tab2Root.claudeActive, true);
  assert.strictEqual(tab2Root.claudeSessionId, '33333333-3333-3333-3333-333333333333');
  assert.strictEqual(
    hidden4.claudeActive,
    false,
    'Generic foreground command (`npm run dev` with claudeActive:false) must NOT persist claudeActive:true'
  );
});

test('Immutable Home on `+` vs external `--new-tab` (`open_tab` SSE), cleanMode isolation, drag-and-drop tab reorder, smart Ctrl+C, link copy guard, fast paste, and tab-switch scroll/repaint', async () => {
  function makeMockEl(tag = 'div', id = '') {
    const attrs = new Map();
    const classes = new Set();
    const listeners = new Map();
    const children = [];
    let rect = { left: 0, top: 0, right: 900, bottom: 600, width: 900, height: 600 };
    const el = {
      tagName: String(tag || 'div').toUpperCase(),
      id,
      hidden: false,
      value: '',
      textContent: '',
      innerHTML: '',
      title: '',
      scrollLeft: 0,
      options: [],
      selectedOptions: [],
      style: {
        setProperty(k, v) { this[k] = v; },
        removeProperty(k) { delete this[k]; },
        getPropertyValue(k) { return this[k] || ''; }
      },
      focus() {},
      blur() {},
      select() {},
      dataset: {},
      children,
      parentNode: null,
      parentElement: null,
      firstElementChild: null,
      isConnected: true,
      clientWidth: 900,
      clientHeight: 600,
      _listeners: listeners,
      _setRect(r) {
        rect = { ...rect, ...r };
      },
      classList: {
        add(...cs) { cs.forEach((c) => c && classes.add(c)); },
        remove(...cs) { cs.forEach((c) => classes.delete(c)); },
        toggle(c, force) {
          const next = force === undefined ? !classes.has(c) : Boolean(force);
          if (next) classes.add(c);
          else classes.delete(c);
          return next;
        },
        contains(c) { return classes.has(c); }
      },
      setAttribute(k, v) { attrs.set(k, String(v)); },
      getAttribute(k) { return attrs.has(k) ? attrs.get(k) : null; },
      hasAttribute(k) { return attrs.has(k); },
      removeAttribute(k) { attrs.delete(k); },
      appendChild(child) {
        if (child && typeof child === 'object') {
          if (child.parentNode && Array.isArray(child.parentNode.children)) {
            const oldIdx = child.parentNode.children.indexOf(child);
            if (oldIdx >= 0) child.parentNode.children.splice(oldIdx, 1);
          }
          child.parentNode = el;
          child.parentElement = el;
          child.isConnected = true;
          children.push(child);
          el.firstElementChild = children[0] || null;
        }
        return child;
      },
      append(...nodes) { nodes.forEach((n) => el.appendChild(n)); },
      remove() {
        if (el.parentNode && Array.isArray(el.parentNode.children)) {
          const i = el.parentNode.children.indexOf(el);
          if (i >= 0) el.parentNode.children.splice(i, 1);
        }
        el.parentNode = null;
        el.parentElement = null;
      },
      replaceWith(other) {
        if (el.parentNode && Array.isArray(el.parentNode.children)) {
          const i = el.parentNode.children.indexOf(el);
          if (i >= 0) {
            el.parentNode.children[i] = other;
            other.parentNode = el.parentNode;
            other.parentElement = el.parentElement;
          }
        }
      },
      insertAdjacentElement(where, node) {
        if (!el.parentNode || !Array.isArray(el.parentNode.children)) return node;
        const arr = el.parentNode.children;
        const oldIdx = arr.indexOf(node);
        if (oldIdx >= 0) arr.splice(oldIdx, 1);
        const idx = arr.indexOf(el);
        if (idx < 0) {
          arr.push(node);
        } else if (where === 'beforebegin') {
          arr.splice(idx, 0, node);
        } else if (where === 'afterend') {
          arr.splice(idx + 1, 0, node);
        }
        node.parentNode = el.parentNode;
        node.parentElement = el.parentElement;
        return node;
      },
      matches(sel) {
        if (!sel) return false;
        if (sel === '[data-ws-tab]') return attrs.has('data-ws-tab');
        if (sel === '[data-ws-tab-close]') return attrs.has('data-ws-tab-close');
        if (sel.includes('[data-ws-tab-close]') && attrs.has('data-ws-tab-close')) return true;
        if (sel.includes('.mdv-term-tab-input') && classes.has('mdv-term-tab-input')) return true;
        return false;
      },
      closest(sel) {
        let cur = el;
        while (cur) {
          if (cur.matches?.(sel)) return cur;
          cur = cur.parentElement || null;
        }
        return null;
      },
      querySelector(sel) {
        if (sel === '.mdv-terminal-wrap') {
          if (!el._wrapEl) {
            el._wrapEl = makeMockEl('div');
            el.appendChild(el._wrapEl);
          }
          return el._wrapEl;
        }
        if (sel === '.mdv-terminal-mount') {
          if (!el._mountEl) {
            el._mountEl = makeMockEl('div');
            (el._wrapEl || el).appendChild(el._mountEl);
          }
          return el._mountEl;
        }
        if (sel === '.mdv-fast-canvas') {
          return el._fastCanvasEl || null;
        }
        return makeMockEl('div');
      },
      querySelectorAll(sel) {
        if (sel === '[data-ws-tab]') {
          return children.filter((c) => c.hasAttribute?.('data-ws-tab'));
        }
        return [];
      },
      getBoundingClientRect() { return rect; },
      addEventListener(type, fn) {
        if (!listeners.has(type)) listeners.set(type, []);
        listeners.get(type).push(fn);
      },
      removeEventListener(type, fn) {
        const list = listeners.get(type);
        if (!list) return;
        const idx = list.indexOf(fn);
        if (idx >= 0) list.splice(idx, 1);
      },
      dispatch(type, ev = {}) {
        const list = [...(listeners.get(type) || [])];
        for (const fn of list) {
          fn(ev);
        }
      },
      scrollIntoView() {},
      setPointerCapture() {},
      hasPointerCapture() { return false; },
      releasePointerCapture() {},
      contains(target) {
        let cur = target;
        while (cur) {
          if (cur === el) return true;
          cur = cur.parentNode || null;
        }
        return false;
      }
    };
    return el;
  }

  const els = new Map();
  const getEl = (id) => {
    if (!els.has(id)) els.set(id, makeMockEl('div', id));
    return els.get(id);
  };

  // Make `#mdv-term-tabs` parse rendered `[data-ws-tab="..."]` tabs into real child mock elements for drag-and-drop!
  const termTabsMock = getEl('mdv-term-tabs');
  let tabsHtml = '';
  Object.defineProperty(termTabsMock, 'innerHTML', {
    get() { return tabsHtml; },
    set(v) {
      tabsHtml = String(v || '');
      termTabsMock.children.length = 0;
      const re = /data-ws-tab="([^"]+)"/g;
      let m;
      let idx = 0;
      while ((m = re.exec(tabsHtml)) !== null) {
        const tabChild = makeMockEl('div');
        tabChild.setAttribute('data-ws-tab', m[1]);
        tabChild._setRect({
          left: idx * 120,
          right: (idx + 1) * 120,
          top: 0,
          bottom: 30,
          width: 120,
          height: 30
        });
        termTabsMock.appendChild(tabChild);
        idx++;
      }
    }
  });

  const createdTerms = [];
  const createdSockets = [];
  const savedSnapshots = [];
  const copiedTexts = [];
  const pendingTimers = [];
  let browserPickerFetches = 0;
  let timerSeq = 1;
  let activeEventSource = null;

  const winListeners = new Map();
  const docObj = {
    title: 'mdv',
    visibilityState: 'visible',
    activeElement: null,
    fullscreenElement: null,
    documentElement: makeMockEl('html'),
    head: makeMockEl('head'),
    body: makeMockEl('body'),
    getElementById(id) { return getEl(id); },
    createElement(tag) { return makeMockEl(tag); },
    createDocumentFragment() { return makeMockEl('fragment'); },
    querySelector() { return null; },
    querySelectorAll() { return []; },
    execCommand() { return true; },
    addEventListener() {},
    removeEventListener() {}
  };

  class MockTerm {
    constructor(opts = {}) {
      this.options = { ...opts };
      this.linkHandler = opts.linkHandler || null;
      this.linkProviders = [];
      this.keyHandler = null;
      this.textarea = makeMockEl('textarea');
      this.element = null;
      this.cols = 90;
      this.rows = 26;
      this._selection = '';
      this._dataListeners = [];
      this.pastedTexts = [];
      this.resetCalls = 0;
      this.scrollToLineCalls = [];
      this.scrollToBottomCalls = 0;
      this.viewportSyncCalls = 0;
      this.unicode = { activeVersion: '11' };
      this._core = {
        viewport: {
          _sync: () => { this.viewportSyncCalls++; }
        },
        _linkifier2: { _mouseDownLink: { dummy: true } }
      };
      this.buffer = {
        active: {
          type: 'normal',
          ydisp: 42,
          ybase: 100,
          viewportY: 42,
          baseY: 100,
          cursorY: 5,
          cursorX: 0,
          length: 126,
          getLine: () => ({
            isWrapped: false,
            length: 40,
            translateToString: () => 'Visita https://example.com/test ahora'
          })
        }
      };
      createdTerms.push(this);
    }
    loadAddon() {}
    open(mount) {
      this.element = makeMockEl('div');
      mount?.appendChild?.(this.element);
    }
    focus() {}
    blur() {}
    write(_d, cb) { if (typeof cb === 'function') cb(); }
    clear() {}
    reset() { this.resetCalls++; }
    refresh() {}
    resize(c, r) { this.cols = c; this.rows = r; }
    hasSelection() { return this._selection.length > 0; }
    getSelection() { return this._selection; }
    clearSelection() { this._selection = ''; }
    select() {}
    selectAll() {}
    scrollLines() {}
    scrollToBottom() {
      this.scrollToBottomCalls++;
      this.buffer.active.ydisp = this.buffer.active.ybase;
    }
    scrollToLine(line) {
      this.scrollToLineCalls.push(line);
      this.buffer.active.ydisp = line;
    }
    registerLinkProvider(p) {
      this.linkProviders.push(p);
      return { dispose() {} };
    }
    paste(txt) {
      this.pastedTexts.push(txt);
      for (const fn of this._dataListeners) fn(txt);
    }
    attachCustomKeyEventHandler(fn) { this.keyHandler = fn; }
    onData(fn) {
      this._dataListeners.push(fn);
      return { dispose() {} };
    }
    onResize() { return { dispose() {} }; }
    onTitleChange() { return { dispose() {} }; }
    onScroll() { return { dispose() {} }; }
    onSelectionChange() { return { dispose() {} }; }
    registerDecoration() { return { onRender() {}, dispose() {} }; }
    dispose() {}
  }

  class MockFit {
    fit() {}
    proposeDimensions() { return { cols: 90, rows: 26 }; }
  }

  class MockWS {
    constructor(url) {
      this.url = url;
      this.readyState = 1;
      this.sent = [];
      createdSockets.push(this);
    }
    send(payload) { this.sent.push(payload); }
    close() { this.readyState = 3; }
    addEventListener() {}
    removeEventListener() {}
  }
  MockWS.OPEN = 1;
  MockWS.CONNECTING = 0;
  MockWS.CLOSING = 2;
  MockWS.CLOSED = 3;

  const initCfg = {
    appVersion: '2.11.6',
    platform: 'windows',
    workspaceDir: 'C:\\Users\\dev\\HomeRepo',
    workspaceName: 'HomeRepo',
    localLaunchDir: 'C:\\Users\\dev\\CliWorktree',
    startupOpenDir: 'C:\\Users\\dev\\CliWorktree',
    startupNewTab: false,
    cleanMode: false,
    pendingOpenTabs: [],
    dirMode: true,
    defaultTheme: 'tokyo',
    defaultZoom: 100,
    defaultUiScale: 100,
    defaultFontPt: 11,
    defaultTermFont: 'iosevka',
    defaultMusicWidget: false,
    defaultMiniBrowser: false,
    maximized: true,
    wsl: {
      available: true,
      distros: [
        { name: 'Ubuntu', isDefault: true, version: 2 },
        { name: 'Debian', isDefault: false, version: 2 }
      ],
      selectedDistro: 'Ubuntu',
      effectiveDistro: 'Ubuntu',
      currentHostDistro: ''
    },
    savedWorkspaceState: {
      version: 3,
      activeTabId: 'tab-1',
      tabs: [
        {
          id: 'tab-1',
          title: 'Principal',
          customTitle: true,
          focusedTermPaneId: 'term-1',
          termTree: {
            type: 'pane',
            kind: 'terminal',
            id: 'term-1',
            cwd: 'C:\\Users\\dev\\HomeRepo',
            wslDistro: 'Debian',
            claudeActive: false
          }
        },
        {
          id: 'tab-2',
          title: 'Secundaria',
          customTitle: true,
          focusedTermPaneId: 'term-2',
          termTree: {
            type: 'pane',
            kind: 'terminal',
            id: 'term-2',
            cwd: 'C:\\Users\\dev\\SecondRepo',
            wslDistro: 'Ubuntu',
            claudeActive: false
          }
        }
      ],
      hiddenTerms: []
    },
    livePtySessions: [],
    clickup: { connected: false },
    google: { connected: false },
    github: { connected: false }
  };

  const sandbox = {
    console,
    Math,
    Date,
    JSON,
    Promise,
    Map,
    Set,
    WeakMap,
    Array,
    Object,
    String,
    Number,
    Boolean,
    RegExp,
    Error,
    Uint8Array,
    ArrayBuffer,
    TextEncoder,
    TextDecoder,
    URL,
    URLSearchParams,
    CSS: { escape: (s) => String(s) },
     __MDV_INITIAL__: initCfg,
    document: docObj,
    localStorage: {
      getItem() { return null; },
      setItem() {},
      removeItem() {}
    },
    navigator: {
      platform: 'Win32',
      userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)',
      clipboard: {
        async writeText(t) { copiedTexts.push(t); },
        async readText() { return 'fast-clip'; }
      },
      sendBeacon(_url, body) {
        try { savedSnapshots.push(JSON.parse(body)); } catch {}
        return true;
      }
    },
    location: { protocol: 'http:', host: '127.0.0.1:43210', origin: 'http://127.0.0.1:43210', search: '' },
    history: { pushState() {}, replaceState() {} },
    performance: { now: () => Date.now() },
    devicePixelRatio: 1,
    innerWidth: 1440,
    innerHeight: 900,
    getSelection() { return { toString: () => '', removeAllRanges() {} }; },
    matchMedia() { return { matches: false, addEventListener() {}, removeEventListener() {} }; },
    requestAnimationFrame(cb) { cb(0); return 1; },
    cancelAnimationFrame() {},
    setTimeout(cb, ms = 0) {
      const id = timerSeq++;
      pendingTimers.push({ id, cb, ms, cleared: false });
      return id;
    },
    clearTimeout(id) {
      const rec = pendingTimers.find((t) => t.id === id);
      if (rec) rec.cleared = true;
    },
    setInterval() { return 1; },
    clearInterval() {},
    ResizeObserver: class { observe() {} disconnect() {} },
    MutationObserver: class { observe() {} disconnect() {} },
    IntersectionObserver: class { observe() {} disconnect() {} },
    WebSocket: MockWS,
    EventSource: class {
      constructor() {
        this._ev = new Map();
        activeEventSource = this;
      }
      addEventListener(type, fn) { this._ev.set(type, fn); }
      emit(type, payload) { this._ev.get(type)?.({ data: JSON.stringify(payload) }); }
      close() {}
    },
    Terminal: MockTerm,
    FitAddon: { FitAddon: MockFit },
    fetch: async (url, opts = {}) => {
      const u = String(url);
      if (u.startsWith('/api/browsers')) {
        browserPickerFetches++;
        return { ok: true, status: 200, json: async () => ({ ok: true, browsers: [] }) };
      }
      if (u === '/api/workspace-state' && opts.method === 'POST') {
        try { savedSnapshots.push(JSON.parse(opts.body)); } catch {}
        return { ok: true, status: 200, json: async () => ({ ok: true }) };
      }
      return { ok: true, status: 200, json: async () => ({ ok: true, items: [], updatesAvailable: false }) };
    },
    addEventListener(type, fn) {
      if (!winListeners.has(type)) winListeners.set(type, []);
      winListeners.get(type).push(fn);
    },
    removeEventListener(type, fn) {
      const arr = winListeners.get(type);
      if (!arr) return;
      const idx = arr.indexOf(fn);
      if (idx >= 0) arr.splice(idx, 1);
    },
    dispatchWindow(type, ev = {}) {
      for (const fn of [...(winListeners.get(type) || [])]) {
        fn(ev);
      }
    }
  };
  sandbox.window = sandbox;
  sandbox.globalThis = sandbox;

  const vm = require('node:vm');
  vm.runInNewContext(src, sandbox, { filename: 'assets/app.js' });

  // 1) Restored `tab-1` & `tab-2`, AND `startupOpenDir` opened `tab-3` in `C:\Users\dev\CliWorktree`
  //    WITHOUT modifying Home (`initCfg.workspaceDir`)!
  assert.strictEqual(initCfg.workspaceDir, 'C:\\Users\\dev\\HomeRepo');
  assert.strictEqual(termTabsMock.children.length, 3, 'Expected 2 restored tabs + 1 external CLI tab');
  const wsTab3 = createdSockets.find((s) => s.url.includes('session_id=term-3'));
  assert.ok(wsTab3, 'Expected term-3 socket for external CLI tab');
  assert.strictEqual(new URL(wsTab3.url).searchParams.get('cwd'), 'C:\\Users\\dev\\CliWorktree');

  // 2) Clicking `+` (`#mdv-term-tab-add`) MUST open in saved Home (`C:\Users\dev\HomeRepo`) with Home's default WSL (`Ubuntu`),
  //    NOT `CliWorktree` and NOT `tab-1`'s `Debian`!
  getEl('mdv-term-tab-add').dispatch('click', {
    preventDefault() {},
    stopPropagation() {}
  });
  assert.strictEqual(termTabsMock.children.length, 4);
  const wsTab4 = createdSockets[createdSockets.length - 1];
  assert.strictEqual(
    new URL(wsTab4.url).searchParams.get('cwd'),
    'C:\\Users\\dev\\HomeRepo',
    'New `+` tab must always open in Home'
  );
  assert.strictEqual(
    new URL(wsTab4.url).searchParams.get('wsl_distro'),
    'Ubuntu',
    'New `+` tab must use Home WSL distro rather than inheriting another pane distro'
  );

  // 3) Receiving SSE `open_tab` (from `mdv --new-tab` run by an AI inside `/home/dev/ai-worktree`) opens a new tab in that worktree!
  assert.ok(activeEventSource, 'Expected EventSource connection to /events');
  activeEventSource.emit('reload', {
    reason: 'open_tab',
    cwd: '/home/dev/ai-worktree',
    wslDistro: 'Ubuntu'
  });
  assert.strictEqual(termTabsMock.children.length, 5);
  const wsTab5 = createdSockets[createdSockets.length - 1];
  assert.strictEqual(new URL(wsTab5.url).searchParams.get('cwd'), '/home/dev/ai-worktree');
  assert.strictEqual(new URL(wsTab5.url).searchParams.get('wsl_distro'), 'Ubuntu');
  assert.strictEqual(initCfg.workspaceDir, 'C:\\Users\\dev\\HomeRepo', 'Home must remain untouched after --new-tab');

  // 4) Drag-and-drop tab reordering: drag the 5th tab (`tab-5`, x=480..600) left past `tab-2` (x=120..240) to index 1!
  const tab5El = termTabsMock.children[4];
  const tab5Id = tab5El.getAttribute('data-ws-tab');
  termTabsMock.dispatch('pointerdown', {
    button: 0,
    pointerId: 7,
    clientX: 520,
    target: tab5El,
    preventDefault() {},
    stopPropagation() {}
  });
  sandbox.dispatchWindow('pointermove', {
    pointerId: 7,
    clientX: 150,
    preventDefault() {}
  });
  sandbox.dispatchWindow('pointerup', {
    pointerId: 7,
    clientX: 150
  });
  for (const t of [...pendingTimers]) {
    if (!t.cleared && t.ms === 0) {
      t.cleared = true;
      t.cb();
    }
  }
  const orderedIds = termTabsMock.children.map((c) => c.getAttribute('data-ws-tab'));
  assert.strictEqual(orderedIds[1], tab5Id, `Expected dragged tab ${tab5Id} at index 1, got ${orderedIds.join(',')}`);

  // 5) Smart `Ctrl+C`: copies when terminal has selection (returning `false` so `\x03` is NOT sent),
  //    and returns `true` (sending `\x03` cancel) ONLY when nothing is selected!
  const activeTerm = createdTerms[createdTerms.length - 1];
  activeTerm._selection = 'texto-seleccionado-en-terminal';
  let ctrlCPrevented = false;
  const keepForXtermWhenSelected = activeTerm.keyHandler({
    type: 'keydown',
    ctrlKey: true,
    shiftKey: false,
    altKey: false,
    metaKey: false,
    code: 'KeyC',
    key: 'c',
    preventDefault() { ctrlCPrevented = true; },
    stopPropagation() {}
  });
  assert.strictEqual(keepForXtermWhenSelected, false, 'Ctrl+C with active selection must NOT pass \\x03 to xterm');
  assert.strictEqual(ctrlCPrevented, true);
  assert.strictEqual(copiedTexts[copiedTexts.length - 1], 'texto-seleccionado-en-terminal');
  assert.strictEqual(activeTerm.hasSelection(), false, 'Selection clears after Ctrl+C copy');

  // Release KeyC, then press Ctrl+C again with NO selection -> must return `true` so xterm sends `\x03` cancel!
  activeTerm.keyHandler({
    type: 'keyup',
    ctrlKey: true,
    shiftKey: false,
    altKey: false,
    metaKey: false,
    code: 'KeyC',
    key: 'c'
  });
  const passCancelWhenUnselected = activeTerm.keyHandler({
    type: 'keydown',
    ctrlKey: true,
    shiftKey: false,
    altKey: false,
    metaKey: false,
    code: 'KeyC',
    key: 'c',
    preventDefault() {},
    stopPropagation() {}
  });
  assert.strictEqual(passCancelWhenUnselected, true, 'Ctrl+C with no selection must pass through to xterm as \\x03 cancel');

  // 6) Link selection & right-click copy over link:
  //    - Selecting a link and right-clicking copies the link and clears `_linkifier2._mouseDownLink`
  //    - Left-clicking when a link was selected on `mousedown` does NOT open browser picker even after xterm clears selection!
  const activePaneSection = docObj.getElementById('mdv-term-zone').children[0];
  const activeWrap = activePaneSection.querySelector('.mdv-terminal-wrap');
  activeTerm._selection = 'https://example.com/test';
  activeWrap.dispatch('pointerdown', {
    button: 2,
    clientX: 40,
    clientY: 20,
    preventDefault() {},
    stopPropagation() {}
  });
  // Simulate xterm having cleared selection if it ever ran, then fire `contextmenu`:
  activeTerm._selection = '';
  for (const fn of activeWrap._listeners.get('contextmenu') || []) {
    await fn({ preventDefault() {}, stopPropagation() {} });
  }
  assert.strictEqual(
    copiedTexts[copiedTexts.length - 1],
    'https://example.com/test',
    'Right-clicking a selected link must copy the link URL'
  );
  assert.strictEqual(activeTerm._core._linkifier2._mouseDownLink, undefined);

  // Simulate left-clicking while a link is selected (user clicking to clear selection): must NOT activate link!
  let providedLinks = [];
  activeTerm.linkProviders[0].provideLinks(1, (res) => { providedLinks = res || []; });
  assert.strictEqual(providedLinks.length, 1);
  activeTerm._selection = 'https://example.com/test';
  activeWrap.dispatch('pointerdown', {
    button: 0,
    detail: 1,
    clientX: 40,
    clientY: 20
  });
  // xterm clears selection on mousedown before mouseup triggers link `activate`:
  activeTerm._selection = '';
  providedLinks[0].activate({ button: 0, detail: 1, ctrlKey: false, metaKey: false });
  for (const t of [...pendingTimers]) {
    if (!t.cleared && t.ms <= 250) {
      t.cleared = true;
      t.cb();
    }
  }
  assert.strictEqual(
    browserPickerFetches,
    0,
    'Clicking to clear a selected link must NOT open browser picker'
  );

  // Whereas Ctrl+Click when nothing is selected opens the link immediately!
  activeWrap.dispatch('pointerdown', {
    button: 0,
    detail: 1,
    clientX: 40,
    clientY: 20
  });
  providedLinks[0].activate({ button: 0, detail: 1, ctrlKey: true, metaKey: false });
  await new Promise((r) => setImmediate(r));
  assert.strictEqual(
    browserPickerFetches,
    1,
    'Ctrl+Click on an unselected link must open browser picker immediately'
  );
  // Close browser picker via backdrop click so keystrokes continue reaching the terminal
  const bpEl = docObj.body.children.find((c) => c.id === 'mdv-browser-picker');
  bpEl?.dispatch?.('click', { target: bpEl, preventDefault() {}, stopPropagation() {} });

  // Plain left-click on an unselected link (even with tiny trackpad jitter <= 8px) must also open browser picker!
  activeWrap.dispatch('pointerdown', {
    button: 0,
    detail: 1,
    clientX: 40,
    clientY: 20
  });
  activeWrap.dispatch('mousemove', {
    buttons: 1,
    clientX: 45,
    clientY: 22
  });
  providedLinks[0].activate({ button: 0, detail: 1, ctrlKey: false, metaKey: false });
  for (const t of pendingTimers.slice()) {
    if (!t.cleared && t.ms === 190) {
      t.cleared = true;
      t.cb();
    }
  }
  await new Promise((r) => setImmediate(r));
  assert.strictEqual(
    bpEl.hidden,
    false,
    'Plain left-click on an unselected link must open browser picker popup'
  );
  bpEl?.dispatch?.('click', { target: bpEl, preventDefault() {}, stopPropagation() {} });

  // 7) Fast native `paste` event on `.mdv-terminal-wrap` delivers text immediately (~0.1ms) without slow external shell spawn
  wsTab5.onmessage?.({
    data: JSON.stringify({
      type: 'ready',
      shellReady: true,
      hasReplay: false,
      claudeState: 'none',
      claudeActive: false,
      cwd: '/home/dev/ai-worktree'
    })
  });
  activeTerm.keyHandler({
    type: 'keydown',
    ctrlKey: true,
    shiftKey: false,
    altKey: false,
    metaKey: false,
    code: 'KeyV',
    key: 'v',
    preventDefault() {},
    stopPropagation() {}
  });
  activeWrap.dispatch('paste', {
    clipboardData: {
      getData(mime) { return mime === 'text/plain' ? 'pegado-instantaneo' : ''; }
    },
    preventDefault() {},
    stopPropagation() {}
  });
  const sentStr5 = wsTab5.sent
    .filter((p) => p instanceof Uint8Array || ArrayBuffer.isView(p))
    .map((p) => new TextDecoder().decode(p))
    .join('');
  assert.ok(
    sentStr5.includes('pegado-instantaneo'),
    `Expected instant native paste bytes on WebSocket, got ${JSON.stringify(sentStr5)}`
  );

  // Window-level native `paste` fallback (e.g. macOS NSMenu `Edición -> Pegar` when focus is on body)
  await new Promise((r) => setTimeout(r, 95));
  for (const fn of winListeners.get('paste') || []) {
    fn({
      target: docObj.body,
      defaultPrevented: false,
      clipboardData: {
        getData(mime) { return mime === 'text/plain' ? 'codigo-oauth-123' : ''; }
      },
      preventDefault() { this.defaultPrevented = true; },
      stopPropagation() {}
    });
  }
  const sentStr5AfterWinPaste = wsTab5.sent
    .filter((p) => p instanceof Uint8Array || ArrayBuffer.isView(p))
    .map((p) => new TextDecoder().decode(p))
    .join('');
  assert.ok(
    sentStr5AfterWinPaste.includes('codigo-oauth-123'),
    `Expected window-level native paste fallback bytes on WebSocket, got ${JSON.stringify(sentStr5AfterWinPaste)}`
  );

  // 8) Switching tabs preserves scrollback line (`ydisp = 42` < `ybase = 100`) and syncs viewport without `term.reset()`!
  activeTerm.buffer.active.ydisp = 42;
  activeTerm.buffer.active.ybase = 100;
  const tab1El = termTabsMock.children[0];
  termTabsMock.dispatch('click', {
    target: tab1El,
    preventDefault() {},
    stopPropagation() {}
  });
  // Simulate DOM detach resetting ydisp to 0 while parked in `#mdv-term-park`:
  activeTerm.buffer.active.ydisp = 0;
  // Switch back to `tab5El`:
  const tab5ElNow = termTabsMock.children.find((c) => c.getAttribute('data-ws-tab') === tab5Id);
  termTabsMock.dispatch('click', {
    target: tab5ElNow,
    preventDefault() {},
    stopPropagation() {}
  });
  assert.strictEqual(activeTerm.resetCalls, 0, 'Switching tabs must NOT reset terminal');
  assert.strictEqual(activeTerm.buffer.active.ydisp, 42, 'Switching tabs must preserve user scrollback position');
  assert.ok(activeTerm.viewportSyncCalls > 0, 'Switching tabs must sync xterm viewport');
});
