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
