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
