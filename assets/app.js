/* Agent Tasks — vanilla UI, no build step. */

const ICONS = {
  grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
  help: '<circle cx="12" cy="12" r="9"/><path d="M9.5 9a2.5 2.5 0 1 1 4.3 1.7c-.8.8-1.8 1.2-1.8 2.8"/><path d="M12 17.2h.01"/>',
  bell: '<path d="M18 8a6 6 0 0 0-12 0c0 7-3 7-3 9h18c0-2-3-2-3-9"/><path d="M10.3 21a1.9 1.9 0 0 0 3.4 0"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .34 1.88l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06A1.7 1.7 0 0 0 15 19.4a1.7 1.7 0 0 0-1 1.55V21a2 2 0 1 1-4 0v-.09A1.7 1.7 0 0 0 9 19.4a1.7 1.7 0 0 0-1.88.34l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.7 1.7 0 0 0 4.6 15a1.7 1.7 0 0 0-1.55-1H3a2 2 0 1 1 0-4h.09A1.7 1.7 0 0 0 4.6 9a1.7 1.7 0 0 0-.34-1.88l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.7 1.7 0 0 0 9 4.6a1.7 1.7 0 0 0 1-1.55V3a2 2 0 1 1 4 0v.09a1.7 1.7 0 0 0 1 1.55 1.7 1.7 0 0 0 1.88-.34l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.7 1.7 0 0 0 19.4 9a1.7 1.7 0 0 0 1.55 1H21a2 2 0 1 1 0 4h-.09a1.7 1.7 0 0 0-1.51 1Z"/>',
  shield: '<path d="M12 3 4 6v6c0 5 3.4 8 8 9 4.6-1 8-4 8-9V6l-8-3Z"/><path d="m9 12 2 2 4-4"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  x: '<path d="M18 6 6 18M6 6l12 12"/>',
  more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
  pencil: '<path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/>',
  trash: '<path d="M3 6h18M8 6V4h8v2M6 6l1 15h10l1-15"/><path d="M10 11v6M14 11v6"/>',
  users: '<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/>',
  bot: '<rect x="4" y="8" width="16" height="11" rx="2"/><path d="M12 8V4M8 4h8"/><circle cx="9" cy="13" r="1"/><circle cx="15" cy="13" r="1"/><path d="M9 17h6"/>',
  message: '<path d="M21 15a4 4 0 0 1-4 4H8l-5 3V7a4 4 0 0 1 4-4h10a4 4 0 0 1 4 4Z"/>',
  clock: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  download: '<path d="M12 3v12"/><path d="m7 10 5 5 5-5"/><path d="M5 21h14"/>',
  copy: '<rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>',
  key: '<circle cx="7.5" cy="15.5" r="4.5"/><path d="m11 12 9-9M17 3l4 4M14 6l4 4"/>',
  check: '<path d="m4 12 5 5L20 6"/>',
  logout: '<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5M21 12H9"/>',
  menu: '<path d="M4 6h16M4 12h16M4 18h16"/>',
  arrow: '<path d="M5 12h14M13 6l6 6-6 6"/>',
  back: '<path d="M19 12H5M11 18l-6-6 6-6"/>',
  alert: '<path d="M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0Z"/><path d="M12 9v4M12 17h.01"/>',
  external: '<path d="M15 3h6v6M10 14 21 3"/><path d="M21 14v5a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5"/>',
  lock: '<rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>',
  refresh: '<path d="M21 12a9 9 0 1 1-2.6-6.4"/><path d="M21 3v6h-6"/>',
  board: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16M15 4v16"/>',
  terminal: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="m7 9 3 3-3 3M13 15h4"/>',
};

function icon(name, cls = '') {
  return `<svg class="icon ${cls}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name] || ''}</svg>`;
}

const esc = (value = '') => String(value).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const nl2br = (value = '') => esc(value).replace(/\n/g, '<br>');

function fmtAgo(iso) {
  if (!iso) return '';
  const time = new Date(iso).getTime();
  if (Number.isNaN(time)) return '';
  const sec = Math.max(0, (Date.now() - time) / 1000);
  if (sec < 60) return 'just now';
  if (sec < 3600) return `${Math.floor(sec / 60)}m ago`;
  if (sec < 86400) return `${Math.floor(sec / 3600)}h ago`;
  if (sec < 604800) return `${Math.floor(sec / 86400)}d ago`;
  return new Date(iso).toLocaleDateString();
}

function fmtDate(value) {
  if (!value) return '';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return value;
  return date.toLocaleDateString(undefined, { month: 'short', day: 'numeric' });
}

function initials(name = '') {
  return name.trim().split(/\s+/).slice(0, 2).map((part) => part[0] || '').join('').toUpperCase() || '?';
}

function avatar(name, cls = '') {
  return `<div class="avatar ${cls}" title="${esc(name)}">${esc(initials(name))}</div>`;
}

function roleBadge(role) {
  if (!role) return '';
  return `<span class="role-badge ${esc(role)}">${esc(role)}</span>`;
}

function emptyState(iconName, title, text) {
  return `<div class="empty">${icon(iconName)}<h3>${esc(title)}</h3><p>${esc(text)}</p></div>`;
}

const state = {
  user: null,
  projects: [],
  instanceName: 'Agent Tasks',
  unread: 0,
  openQuestions: 0,
  pageTitle: '',
  pageCrumb: '',
  projectData: null,
  taskData: null,
  taskId: null,
  adminData: null,
  adminTab: 'overview',
  questions: [],
  questionStatus: 'open',
  notifications: [],
  overlay: null,
  pendingPlugin: null,
  pendingPluginMeta: null,
  workspaceAgents: [],
  lastNotificationId: null,
  pollTimer: null,
  pollInitialized: false,
  currentRoute: '/',
};

/* ------------------------------------------------------------------ */
/* API                                                                 */
/* ------------------------------------------------------------------ */

async function api(path, options = {}) {
  const opts = { credentials: 'same-origin', ...options };
  opts.headers = { ...(options.headers || {}) };
  if (opts.body && typeof opts.body !== 'string') {
    opts.headers['Content-Type'] = 'application/json';
    opts.body = JSON.stringify(opts.body);
  }
  const response = await fetch(`/api${path}`, opts);
  const text = await response.text();
  let data = null;
  if (text) {
    try { data = JSON.parse(text); } catch { data = { error: text }; }
  }
  if (!response.ok) {
    if (response.status === 401 && state.user) {
      state.user = null;
      stopPolling();
      renderLogin('Your session expired. Sign in again.');
    }
    throw new Error(data?.error || `Request failed (${response.status})`);
  }
  return data || {};
}

/* ------------------------------------------------------------------ */
/* Toasts and modals                                                   */
/* ------------------------------------------------------------------ */

function toast(message, type = 'info') {
  const wrap = document.getElementById('toasts');
  if (!wrap) return;
  const node = document.createElement('div');
  node.className = `toast ${type}`;
  node.textContent = message;
  wrap.appendChild(node);
  setTimeout(() => node.remove(), 4200);
}

function closeModal() {
  if (state.overlay) {
    state.overlay.remove();
    state.overlay = null;
  }
}

function openModal(html, size = '') {
  closeModal();
  const overlay = document.createElement('div');
  overlay.className = 'overlay';
  overlay.innerHTML = `<div class="modal ${size}">${html}</div>`;
  overlay.addEventListener('mousedown', (event) => {
    if (event.target === overlay) closeModal();
  });
  document.body.appendChild(overlay);
  state.overlay = overlay;
  const focusable = overlay.querySelector('input, textarea, select, button');
  if (focusable) setTimeout(() => focusable.focus(), 30);
}

function modalHead(title, sub = '') {
  return `<div class="modal-head">
    <div><h2>${esc(title)}</h2>${sub ? `<div class="sub">${esc(sub)}</div>` : ''}</div>
    <button class="modal-close" type="button" data-action="close-modal" title="Close">${icon('x')}</button>
  </div>`;
}

function confirmDialog(message, action, label = 'Confirm', danger = true) {
  openModal(`${modalHead('Are you sure?')}<div class="modal-body"><p class="muted">${esc(message)}</p></div>
    <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button>
    <button class="btn ${danger ? 'btn-danger' : 'btn-primary'}" type="button" data-action="${esc(action)}">${esc(label)}</button></div>`);
}

/* ------------------------------------------------------------------ */
/* Auth and bootstrap                                                  */
/* ------------------------------------------------------------------ */

function renderLogin(message = '') {
  state.pageTitle = '';
  document.title = 'Sign in · Agent Tasks';
  document.getElementById('app').innerHTML = `
    <div class="login-shell"><div class="login-card">
      <div class="login-brand">
        <div class="brand-mark">AT</div>
        <div><h1>Agent Tasks</h1></div>
      </div>
      <form class="panel login-panel col" data-form="login">
        ${message ? `<div class="warn-box">${esc(message)}</div>` : ''}
        <div class="field"><label for="login-username">Username</label>
          <input class="input" id="login-username" name="username" autocomplete="username" autofocus required /></div>
        <div class="field"><label for="login-password">Password</label>
          <input class="input" id="login-password" name="password" type="password" autocomplete="current-password" required /></div>
        <button class="btn btn-primary btn-block" type="submit">Sign in</button>
        <p class="note">Accounts are created by an administrator. Unauthenticated visitors cannot view board content.</p>
      </form>
      <div class="login-foot">Agent Tasks · self-hosted</div>
    </div></div>`;
}

async function boot() {
  try {
    const data = await api('/bootstrap');
    state.user = data.user;
    state.projects = data.projects || [];
    state.instanceName = data.instance_name || 'Agent Tasks';
    state.unread = data.unread_notifications || 0;
    state.openQuestions = data.open_questions || 0;
    if (!state.pollTimer) startPolling();
    await route();
  } catch (error) {
    if (!state.user) {
      renderLogin();
    } else {
      toast(error.message, 'error');
      document.getElementById('app').innerHTML = `<div class="content">${emptyState('alert', 'Could not load the board', error.message)}</div>`;
    }
  }
}

async function refreshBootstrap() {
  try {
    const data = await api('/bootstrap');
    state.user = data.user;
    state.projects = data.projects || [];
    state.instanceName = data.instance_name || state.instanceName;
    state.unread = data.unread_notifications || 0;
    state.openQuestions = data.open_questions || 0;
    updateBadges();
  } catch { /* ignore */ }
}

function startPolling() {
  stopPolling();
  state.pollInitialized = false;
  state.pollTimer = setInterval(pollNotifications, 30000);
  state.agentTimer = setInterval(refreshAgentStatus, 12000);
  pollNotifications();
}

function stopPolling() {
  if (state.pollTimer) clearInterval(state.pollTimer);
  if (state.agentTimer) clearInterval(state.agentTimer);
  state.pollTimer = null;
  state.agentTimer = null;
}

async function refreshAgentStatus() {
  if (!state.user || !state.projectData || state.overlay) return;
  if (!location.hash.startsWith('#/projects/')) return;
  const id = state.projectData.project.id;
  try {
    const [agentsData, sessionsData] = await Promise.all([
      api(`/projects/${id}/agents`),
      api(`/projects/${id}/sessions`),
    ]);
    if (!state.projectData || state.projectData.project.id !== id) return;
    state.projectData.agents = agentsData.agents || [];
    state.projectData.sessions = sessionsData.sessions || [];
    const project = state.projectData;
    const canManage = project.role === 'owner' || project.role === 'admin';
    const replacePanel = (panelId, html) => {
      const current = document.getElementById(panelId);
      if (current && html) {
        const holder = document.createElement('div');
        holder.innerHTML = html;
        current.replaceWith(holder.firstElementChild);
      }
    };
    replacePanel('agent-status-panel', agentStatusPanelHtml(project.agents, project.tasks, canManage, project.project.name));
    replacePanel('session-status-panel', sessionStatusPanelHtml(project.sessions || [], canManage));
  } catch { /* ignore */ }
}

async function pollNotifications() {
  if (!state.user) return;
  try {
    const data = await api('/notifications');
    state.notifications = data.notifications || [];
    state.unread = data.unread || 0;
    const newest = state.notifications[0]?.id || null;
    if (!state.pollInitialized) {
      state.pollInitialized = true;
      state.lastNotificationId = newest;
    } else {
      for (const notification of state.notifications) {
        if (notification.id === state.lastNotificationId) break;
        if (!notification.is_read) {
          if (state.user.notify_browser && 'Notification' in window && Notification.permission === 'granted') {
            try { new Notification(notification.title, { body: notification.body }); } catch { /* ignore */ }
          }
          toast(notification.title, 'info');
        }
      }
      state.lastNotificationId = newest;
    }
    updateBadges();
  } catch { /* ignore */ }
}

function updateBadges() {
  const bell = document.getElementById('bell-dot');
  if (bell) bell.classList.toggle('hidden', state.unread === 0);
  const unread = document.getElementById('nav-unread');
  if (unread) {
    unread.textContent = state.unread > 99 ? '99+' : String(state.unread);
    unread.classList.toggle('hidden', state.unread === 0);
    unread.classList.toggle('hot', state.unread > 0);
  }
  const questions = document.getElementById('nav-questions');
  if (questions) {
    questions.textContent = state.openQuestions > 99 ? '99+' : String(state.openQuestions);
    questions.classList.toggle('hidden', state.openQuestions === 0);
    questions.classList.toggle('hot', state.openQuestions > 0);
  }
}

/* ------------------------------------------------------------------ */
/* Routing and shell                                                   */
/* ------------------------------------------------------------------ */

async function route() {
  const hash = location.hash.replace(/^#/, '') || '/';
  state.currentRoute = hash;
  state.overlay && closeModal();
  state.taskId = null;
  state.taskData = null;
  if (!state.user) { renderLogin(); return; }

  const parts = hash.split('/').filter(Boolean);
  try {
    if (parts[0] === 'projects' && parts[1]) {
      await loadProject(parts[1]);
      renderProjectView();
    } else if (parts[0] === 'tasks' && parts[1]) {
      await renderTaskRoute(parts[1]);
    } else if (parts[0] === 'questions') {
      await renderQuestionsView();
    } else if (parts[0] === 'notifications') {
      await renderNotifications();
    } else if (parts[0] === 'settings') {
      renderSettingsView();
    } else if (parts[0] === 'admin') {
      if (state.user.role !== 'admin') { location.hash = '#/'; return; }
      await renderAdminView();
    } else {
      renderDashboard();
    }
  } catch (error) {
    toast(error.message, 'error');
    document.getElementById('app').innerHTML = shellHtml(`<div class="content">${emptyState('alert', 'Something went wrong', error.message)}</div>`, '');
  }
}

function shellHtml(content, active, actions = '') {
  const projects = state.projects;
  const projectItems = projects.map((project) => {
    const isActive = active === `project:${project.id}`;
    return `<a class="nav-project ${isActive ? 'active' : ''}" href="#/projects/${esc(project.id)}">
      <span class="project-dot"></span><span class="grow" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(project.name)}</span>
      ${project.open_questions > 0 ? `<span class="nav-count hot">${project.open_questions}</span>` : ''}
    </a>`;
  }).join('');

  const navItem = (href, label, iconName, badgeId, count) => `
    <a class="nav-item ${active === href ? 'active' : ''}" href="${href}">
      ${icon(iconName)}<span class="grow">${label}</span>
      ${badgeId ? `<span id="${badgeId}" class="nav-count ${count > 0 ? 'hot' : 'hidden'}">${count > 99 ? '99+' : count}</span>` : ''}
    </a>`;

  const adminNav = state.user.role === 'admin'
    ? `<div class="nav-section"><div class="nav-label">Administration</div>
        ${navItem('#/admin', 'Admin panel', 'shield', '', 0)}
      </div>` : '';

  return `
  <div class="shell">
    <aside class="sidebar" id="sidebar">
      <a class="brand" href="#/">
        <div class="brand-mark">AT</div>
        <div><div class="brand-name">${esc(state.instanceName)}</div><div class="brand-sub">agent workspace</div></div>
      </a>
      <div class="sidebar-scroll">
        <div class="nav-section">
          ${navItem('#/', 'Overview', 'grid', '', 0)}
          ${navItem('#/questions', 'Questions', 'help', 'nav-questions', state.openQuestions)}
          ${navItem('#/notifications', 'Notifications', 'bell', 'nav-unread', state.unread)}
        </div>
        <div class="nav-section">
          <div class="nav-label"><span>Projects</span><button class="btn btn-ghost btn-xs" type="button" data-action="new-project" title="New project">${icon('plus')}</button></div>
          ${projectItems || '<div class="note" style="padding:6px 8px">No projects yet.</div>'}
        </div>
        ${adminNav}
      </div>
      <div class="sidebar-foot">
        <a class="user-chip" href="#/settings">
          ${avatar(state.user.display_name, 'accent')}
          <div class="grow" style="min-width:0"><div class="small strong" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(state.user.display_name)}</div>
          <div class="tiny faint">@${esc(state.user.username)}${state.user.role === 'admin' ? ' · admin' : ''}</div></div>
        </a>
        <button class="btn btn-ghost btn-sm" type="button" data-action="logout">${icon('logout')} Sign out</button>
      </div>
    </aside>
    <div class="main">
      <header class="topbar">
        <div class="row" style="min-width:0">
          <button class="btn btn-icon btn-ghost mobile-only" type="button" data-action="toggle-sidebar" title="Menu">${icon('menu')}</button>
          <div style="min-width:0">
            <div class="crumb">${state.pageCrumb || ''}</div>
            <div class="strong" style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(state.pageTitle)}</div>
          </div>
        </div>
        <div class="topbar-actions">
          ${actions}
          <a class="btn btn-icon btn-ghost" href="#/notifications" title="Notifications" style="position:relative">${icon('bell')}<span id="bell-dot" class="unread-dot ${state.unread === 0 ? 'hidden' : ''}" style="position:absolute;top:4px;right:4px;margin:0"></span></a>
        </div>
      </header>
      ${content}
    </div>
  </div>`;
}

function setPage(title, crumb) {
  state.pageTitle = title;
  state.pageCrumb = crumb;
  document.title = `${title} · ${state.instanceName}`;
}

/* ------------------------------------------------------------------ */
/* Dashboard                                                           */
/* ------------------------------------------------------------------ */

function renderDashboard() {
  setPage('Overview', 'Workspace');
  const projects = state.projects;
  const taskCount = projects.reduce((sum, project) => sum + Number(project.task_count || 0), 0);
  const questionCount = projects.reduce((sum, project) => sum + Number(project.open_questions || 0), 0);
  const memberCount = projects.reduce((sum, project) => sum + Number(project.member_count || 0), 0);

  const cards = projects.map((project) => `
    <a class="project-card" href="#/projects/${esc(project.id)}">
      <div class="spread"><div class="name">${esc(project.name)}</div>${roleBadge(project.role)}</div>
      <div class="desc">${esc(project.description || 'No description yet.')}</div>
      <div class="project-meta">
        <span>${icon('users')}${project.member_count}</span>
        <span>${icon('board')}${project.task_count}</span>
        ${project.open_questions > 0 ? `<span style="color:var(--orange)">${icon('help')}${project.open_questions}</span>` : ''}
        <span style="margin-left:auto">${fmtAgo(project.updated_at)}</span>
      </div>
    </a>`).join('');

  const content = `<div class="content">
    <div class="page-head">
      <div><div class="page-title"><h1>Overview</h1></div>
        <p>Boards you own or collaborate on. Agents work through scoped MCP tokens; everything they do lands here.</p></div>
      <button class="btn btn-primary" type="button" data-action="new-project">${icon('plus')} New project</button>
    </div>
    <div class="stat-grid" style="margin-bottom:22px">
      <div class="stat"><div class="label">Projects</div><div class="value">${projects.length}</div><div class="hint">owned or shared</div></div>
      <div class="stat"><div class="label">Tasks</div><div class="value">${taskCount}</div><div class="hint">across all boards</div></div>
      <div class="stat"><div class="label">Open questions</div><div class="value" style="${questionCount ? 'color:var(--orange)' : ''}">${questionCount}</div><div class="hint">waiting for a human</div></div>
      <div class="stat"><div class="label">Members</div><div class="value">${memberCount}</div><div class="hint">humans with access</div></div>
    </div>
    <div class="section-title spread" style="margin-bottom:12px"><h2>Projects</h2><span class="small faint">${projects.length} total</span></div>
    ${projects.length ? `<div class="project-grid">${cards}</div>` : emptyState('grid', 'No projects yet', 'Create a project to get a Backlog, In Progress, Blocked and Done board.')}
  </div>`;

  document.getElementById('app').innerHTML = shellHtml(content, '#/');
}

/* ------------------------------------------------------------------ */
/* Project board                                                       */
/* ------------------------------------------------------------------ */

async function loadProject(id) {
  const data = await api(`/projects/${id}`);
  state.projectData = data;
  return data;
}

function taskTitleById(tasks, id) {
  const found = tasks.find((task) => task.id === id);
  return found ? found.title : id;
}

function taskCard(task, project) {
  const list = project.lists.find((item) => item.id === task.list_id);
  const blocked = list?.kind === 'blocked';
  const isActiveList = list && ['normal', 'backlog', 'in-progress'].includes(list.kind);
  const assignee = task.assignee_agent_name || task.assignee_name;
  const blockedBy = (task.blocked_by || []).map((value) => taskTitleById(project.tasks, value)).filter(Boolean);
  const due = task.due_date ? `<span>${icon('clock')}${fmtDate(task.due_date)}</span>` : '';
  return `<div class="task-card ${blocked ? 'blocked' : ''}" draggable="true" data-task-id="${esc(task.id)}" data-action="open-task" data-id="${esc(task.id)}">
    <div class="title">${esc(task.title)}</div>
    ${task.description ? `<div class="desc">${esc(task.description)}</div>` : ''}
    ${blocked && task.blocked_reason ? `<div class="blocked-note">${icon('alert')}<span>${esc(task.blocked_reason)}${blockedBy.length ? ` · blocked by ${esc(blockedBy.join(', '))}` : ''}</span></div>` : ''}
    <div class="card-meta">
      ${assignee ? `<span class="row" style="gap:5px">${avatar(assignee, task.assignee_agent_name ? 'agent' : '')}<span>${esc(assignee)}</span></span>` : '<span>Unassigned</span>'}
      ${due}
      <div class="card-badges">
        ${task.comment_count ? `<span class="card-badge">${icon('message')}${task.comment_count}</span>` : ''}
        ${task.open_question_count ? `<span class="card-badge hot">${icon('help')}${task.open_question_count}</span>` : ''}
        ${blocked ? `<span class="card-badge warn">${icon('alert')}</span>` : ''}
      </div>
    </div>
    ${task.assignee_agent_name && isActiveList ? (() => {
        const agent = project.agents.find(a => a.name === task.assignee_agent_name);
        const agentStatus = agent?.status || 'offline';
        return agentStatus === 'online' ? `<div class="agent-active"><span class="agent-dot status-online"></span><span class="tiny">${esc(task.assignee_agent_name)} working</span></div>` : '';
      })() : ''}
  </div>`;
}

function agentStatusPanelHtml(agents, tasks, canManage, projectName = '') {
  if (!agents.length) return '';
  const agentTaskCounts = new Map();
  for (const task of tasks) {
    if (task.assignee_agent_name) {
      const count = agentTaskCounts.get(task.assignee_agent_name) || 0;
      agentTaskCounts.set(task.assignee_agent_name, count + 1);
    }
  }
  return `<div class="agent-status-panel" id="agent-status-panel">
    <div class="agent-status-header">
      <span>${icon('bot')} Agents</span>
      <span class="status-legend">
        <span class="legend-item"><span class="status-dot status-online"></span>Online</span>
        <span class="legend-item"><span class="status-dot status-idle"></span>Idle</span>
        <span class="legend-item"><span class="status-dot status-offline"></span>Offline</span>
      </span>
      ${canManage ? `<button class="btn btn-sm" type="button" data-action="start-project">${icon('play')} Start all</button>` : ''}
    </div>
    ${agents.map((agent) => {
      const assignedCount = agentTaskCounts.get(agent.name) || 0;
      const status = agent.status || 'offline';
      const statusLabel = status === 'online' ? 'Online' : status === 'idle' ? 'Idle' : status === 'revoked' ? 'Revoked' : 'Offline';
      const statusClass = status === 'online' ? 'status-online' : status === 'idle' ? 'status-idle' : status === 'revoked' ? 'status-revoked' : 'status-offline';
      const hasSession = !!agent.session_status;
      const canStart = canManage && hasSession && status !== 'revoked';
      const assignCmd = agent.assign_command || agent.plugin_command;
      return `<div class="agent-status-row">
        <span class="status-dot ${statusClass}" title="${statusLabel}"></span>
        <span class="status-label">${statusLabel}</span>
        <span class="agent-name">${esc(agent.name)}</span>
        ${assignedCount > 0 ? `<span class="agent-task-count">${assignedCount} task${assignedCount > 1 ? 's' : ''}</span>` : ''}
        ${canStart
          ? `<button class="btn btn-sm btn-primary agent-start-btn" type="button" data-action="start-agent-task" data-agent="${esc(agent.name)}">${icon('play')} Start</button>`
          : (canManage && status !== 'revoked' ? `<span class="agent-bind-line"><code>/${esc(assignCmd)} ${esc(projectName)}</code><button class="btn btn-xs" type="button" data-action="copy-text" data-text="/${esc(assignCmd)} ${esc(projectName)}">${icon('copy')}</button></span>` : '')}
      </div>`;
    }).join('')}
  </div>`;
}

function sessionStatusPanelHtml(sessions, canManage) {
  if (!sessions.length) {
    return `<div class="agent-status-panel" id="session-status-panel">
      <div class="agent-status-header"><span>${icon('terminal')} Connected sessions</span>
        ${canManage ? `<span class="agent-hint">Use the <code>/agent-tasks-assign</code> command shown in the Agents panel to bind a chat here.</span>` : ''}
      </div>
    </div>`;
  }
  return `<div class="agent-status-panel" id="session-status-panel">
    <div class="agent-status-header">
      <span>${icon('terminal')} Connected sessions</span>
      <span class="status-legend">
        <span class="legend-item"><span class="status-dot status-online"></span>Online</span>
        <span class="legend-item"><span class="status-dot status-idle"></span>Idle</span>
        <span class="legend-item"><span class="status-dot status-offline"></span>Offline</span>
      </span>
      ${canManage ? `<button class="btn btn-sm" type="button" data-action="start-project">${icon('play')} Start all</button>` : ''}
    </div>
    ${sessions.map((session) => {
      const status = session.status || 'offline';
      const statusLabel = status === 'online' ? 'Online' : status === 'idle' ? 'Idle' : 'Offline';
      const statusClass = status === 'online' ? 'status-online' : status === 'idle' ? 'status-idle' : 'status-offline';
      return `<div class="agent-status-row">
        <span class="status-dot ${statusClass}" title="${statusLabel}"></span>
        <span class="status-label">${statusLabel}</span>
        <div class="session-main">
          <div class="agent-name">${esc(session.agent_name)}</div>
          <div class="session-id"><code>${esc(session.session_id.slice(0, 18))}…</code><button class="btn btn-xs" type="button" data-action="copy-text" data-text="${esc(session.session_id)}">${icon('copy')}</button></div>
        </div>
        ${canManage ? `<div class="agent-actions">
          <button class="btn btn-sm btn-primary agent-start-btn" type="button" data-action="start-session" data-session="${esc(session.session_id)}">${icon('play')} Start</button>
          <button class="btn btn-sm btn-danger" type="button" data-action="detach-session" data-session="${esc(session.session_id)}" title="Unbind this chat from the project">Unbind</button>
        </div>` : ''}
      </div>`;
    }).join('')}
  </div>`;
}

function renderProjectView() {
  const project = state.projectData;
  if (!project) return;
  const p = project.project;
  const role = project.role;
  const canManage = role === 'owner' || role === 'admin';
  setPage(p.name, `<a href="#/">Overview</a> / Project`);
  const tasksByList = new Map(project.lists.map((list) => [list.id, []]));
  project.tasks.forEach((task) => {
    if (!tasksByList.has(task.list_id)) tasksByList.set(task.list_id, []);
    tasksByList.get(task.list_id).push(task);
  });
  for (const tasks of tasksByList.values()) tasks.sort((a, b) => a.position - b.position);

  const columns = project.lists.map((list) => {
    const tasks = tasksByList.get(list.id) || [];
    const kindLabel = list.kind !== 'normal' ? `<span class="column-kind ${esc(list.kind)}">${esc(list.kind)}</span>` : '';
    return `<section class="column" data-list-id="${esc(list.id)}">
      <div class="column-head">
        <div class="column-title">${esc(list.name)}<span class="column-count">${tasks.length}</span>${kindLabel}</div>
        <div class="column-actions">
          <button class="btn btn-icon btn-ghost btn-xs" type="button" data-action="rename-list" data-id="${esc(list.id)}" title="Rename list">${icon('pencil')}</button>
          ${list.kind === 'normal' ? `<button class="btn btn-icon btn-ghost btn-xs" type="button" data-action="delete-list" data-id="${esc(list.id)}" title="Delete list">${icon('trash')}</button>` : ''}
        </div>
      </div>
      <div class="column-body" data-list-id="${esc(list.id)}">
        ${tasks.map((task) => taskCard(task, project)).join('')}
      </div>
      <div class="column-foot"><button class="add-card-btn" type="button" data-action="add-task" data-list="${esc(list.id)}">${icon('plus')} Add task</button></div>
    </section>`;
  }).join('');

  // Build agent status panel - show all project agents with real-time status
  const agentStatusPanel = agentStatusPanelHtml(project.agents, project.tasks, canManage, project.project.name);
  const sessionStatusPanel = sessionStatusPanelHtml(project.sessions || [], canManage);

  const content = `<div class="content">
    <div class="page-head">
      <div>
        <div class="page-title"><h1>${esc(p.name)}</h1>${roleBadge(role)}</div>
        <p>${esc(p.description || 'No description yet.')}</p>
      </div>
      <div class="row-wrap">
        <button class="btn" type="button" data-action="open-members">${icon('users')} Members <span class="faint mono">${project.members.length}</span></button>
        <button class="btn" type="button" data-action="open-agents">${icon('bot')} Agents <span class="faint mono">${project.agents.length}</span></button>
        ${canManage ? `<button class="btn" type="button" data-action="project-settings">${icon('settings')} Settings</button>` : ''}
        <button class="btn btn-primary" type="button" data-action="new-task">${icon('plus')} New task</button>
      </div>
    </div>
    <div class="board-wrap"><div class="board">${columns}
      <div class="add-column"><button class="btn" type="button" data-action="add-list">${icon('plus')} Add list</button></div>
    </div></div>
    ${agentStatusPanel}
    ${sessionStatusPanel}
    <div class="row" style="margin-top:14px;color:var(--faint);font-size:10.5px">
      <span style="margin-left:auto">Updated ${fmtAgo(p.updated_at)}</span>
    </div>
  </div>`;

  document.getElementById('app').innerHTML = shellHtml(content, `project:${p.id}`);
  wireBoard();
}

function wireBoard() {
  document.querySelectorAll('.task-card[draggable="true"]').forEach((card) => {
    card.addEventListener('dragstart', (event) => {
      event.dataTransfer.setData('text/plain', card.dataset.taskId);
      event.dataTransfer.effectAllowed = 'move';
      card.classList.add('dragging');
    });
    card.addEventListener('dragend', () => card.classList.remove('dragging'));
  });
  document.querySelectorAll('.column-body').forEach((body) => {
    body.addEventListener('dragover', (event) => {
      event.preventDefault();
      event.dataTransfer.dropEffect = 'move';
      body.classList.add('drag-over');
    });
    body.addEventListener('dragleave', (event) => {
      if (!body.contains(event.relatedTarget)) body.classList.remove('drag-over');
    });
    body.addEventListener('drop', async (event) => {
      event.preventDefault();
      body.classList.remove('drag-over');
      const taskId = event.dataTransfer.getData('text/plain');
      if (!taskId) return;
      try {
        await api(`/tasks/${taskId}/move`, { method: 'POST', body: { list_id: body.dataset.listId } });
        await loadProject(state.projectData.project.id);
        renderProjectView();
      } catch (error) { toast(error.message, 'error'); }
    });
  });
}

function openCreateTaskModal(listId = '') {
  const project = state.projectData;
  if (!project) return;
  const list = project.lists.find((item) => item.id === listId) || project.lists.find((item) => item.kind === 'normal') || project.lists[0];
  const listOptions = project.lists.map((item) => `<option value="${esc(item.id)}" ${item.id === list?.id ? 'selected' : ''}>${esc(item.name)}</option>`).join('');
  const memberOptions = project.members.map((member) => `<option value="${esc(member.id)}">${esc(member.display_name)} (@${esc(member.username)})</option>`).join('');
  openModal(`${modalHead('New task', project.project.name)}
    <form data-form="create-task">
      <div class="modal-body col">
        <div class="field"><label>Title</label><input class="input" name="title" required autofocus placeholder="What needs to be done?" /></div>
        <div class="field"><label>Description</label><textarea class="textarea" name="description" placeholder="Context, acceptance criteria, links..."></textarea></div>
        <div class="form-grid">
          <div class="field"><label>List</label><select class="select" name="list_id">${listOptions}</select></div>
          <div class="field"><label>Assignee</label><select class="select" name="assignee_id"><option value="">Unassigned</option>${memberOptions}</select></div>
        </div>
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">Create task</button></div>
    </form>`);
}

function openListModal(listId = '') {
  const project = state.projectData;
  if (!project) return;
  const list = listId ? project.lists.find((item) => item.id === listId) : null;
  openModal(`${modalHead(list ? 'Edit list' : 'New list', project.project.name)}
    <form data-form="${list ? 'update-list' : 'create-list'}" data-id="${esc(listId)}">
      <div class="modal-body col">
        <div class="field"><label>Name</label><input class="input" name="name" required value="${esc(list?.name || '')}" placeholder="e.g. Review" /></div>
        ${list ? '' : `<div class="field"><label>Kind</label><select class="select" name="kind"><option value="normal">Normal</option><option value="blocked">Blocked</option><option value="done">Done</option></select><p class="note">A project can have at most one blocked list and one done list.</p></div>`}
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">${list ? 'Save' : 'Create list'}</button></div>
    </form>`);
}

function openProjectSettings() {
  const project = state.projectData;
  if (!project) return;
  openModal(`${modalHead('Project settings', project.project.name)}
    <form data-form="update-project">
      <div class="modal-body col">
        <div class="field"><label>Name</label><input class="input" name="name" required value="${esc(project.project.name)}" /></div>
        <div class="field"><label>Description</label><textarea class="textarea" name="description">${esc(project.project.description)}</textarea></div>
        <div class="divider"></div>
        <div class="spread"><div><div class="strong">Delete project</div><p class="note">Deletes lists, tasks, comments, questions and agents. This cannot be undone.</p></div>
          <button class="btn btn-danger" type="button" data-action="delete-project">Delete</button></div>
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">Save changes</button></div>
    </form>`);
}

/* ------------------------------------------------------------------ */
/* Members and agents                                                  */
/* ------------------------------------------------------------------ */

function permissionsSummary(permissions) {
  const labels = { read: 'read', create_tasks: 'create', move_tasks: 'move', edit_tasks: 'edit', comment: 'comment', ask_questions: 'ask', complete_tasks: 'complete', delete_tasks: 'delete' };
  const enabled = Object.entries(labels).filter(([key]) => permissions?.[key]).map(([, label]) => label);
  return enabled.length ? enabled.join(', ') : 'none';
}

function permissionChecks(permissions = {}, prefix = '', includeScope = false) {
  const items = [
    ['read', 'Read tasks, comments and questions'],
    ['create_tasks', 'Create tasks'],
    ['move_tasks', 'Move tasks and block/unblock'],
    ['edit_tasks', 'Edit task title and description'],
    ['comment', 'Add comments'],
    ['ask_questions', 'Ask questions'],
    ['complete_tasks', 'Complete tasks'],
    ['delete_tasks', 'Delete tasks'],
  ];
  const checks = items.map(([key, label]) => `<label class="check"><input type="checkbox" name="${prefix}${key}" ${permissions[key] ? 'checked' : ''} /><span>${label}</span></label>`).join('');
  const scope = includeScope
    ? `<label class="check"><input type="checkbox" name="${prefix}restricted" ${permissions.restricted ? 'checked' : ''} /><span>Restrict this token to this project only</span></label>`
    : '';
  return `<div class="col" style="gap:7px">${checks}${scope}</div>`;
}

function readPermissions(form, prefix = '') {
  const keys = ['read', 'create_tasks', 'move_tasks', 'edit_tasks', 'comment', 'ask_questions', 'complete_tasks', 'delete_tasks'];
  const out = {};
  for (const key of keys) out[key] = !!form.querySelector(`[name="${prefix}${key}"]`)?.checked;
  const restricted = form.querySelector(`[name="${prefix}restricted"]`);
  if (restricted) out.restricted = !!restricted.checked;
  return out;
}

function openMembersModal() {
  const project = state.projectData;
  if (!project) return;
  const canManage = project.role === 'owner' || project.role === 'admin';
  const rows = project.members.map((member) => `<div class="list-item">
    ${avatar(member.display_name, member.role === 'owner' ? 'accent' : '')}
    <div class="grow"><div class="row"><span class="strong">${esc(member.display_name)}</span>${roleBadge(member.role)}</div><div class="tiny faint">@${esc(member.username)}</div></div>
    ${canManage && member.role !== 'owner' ? `<button class="btn btn-ghost btn-sm btn-danger" type="button" data-action="remove-member" data-user="${esc(member.id)}">Remove</button>` : ''}
  </div>`).join('');
  openModal(`${modalHead('Project members', project.project.name)}
    <div class="modal-body col">
      <div class="panel" style="box-shadow:none">${rows || '<div class="panel-body muted">No members.</div>'}</div>
      ${canManage ? `<form class="row" data-form="add-member" style="align-items:flex-end">
        <div class="field grow"><label>Add by username</label><input class="input" name="username" placeholder="username" required /></div>
        <button class="btn btn-primary" type="submit">${icon('plus')} Add member</button>
      </form><p class="note">The person needs an account first. Administrators create accounts in the admin panel.</p>` : ''}
    </div>`);
}

function openAgentsModal() {
  const project = state.projectData;
  if (!project) return;
  const canManage = project.role === 'owner' || project.role === 'admin';
  const agentTaskCounts = new Map();
  for (const task of project.tasks) {
    if (task.assignee_agent_name) {
      const count = agentTaskCounts.get(task.assignee_agent_name) || 0;
      agentTaskCounts.set(task.assignee_agent_name, count + 1);
    }
  }
  const rows = project.agents.map((agent) => {
    const assignedCount = agentTaskCounts.get(agent.name) || 0;
    const status = agent.status || 'offline';
    const statusLabel = status === 'online' ? 'Online' : status === 'idle' ? 'Idle' : status === 'revoked' ? 'Revoked' : 'Offline';
    const statusClass = status === 'online' ? 'status-online' : status === 'idle' ? 'status-idle' : status === 'revoked' ? 'status-revoked' : 'status-offline';
    const hasSession = !!agent.session_status;
    const canStart = hasSession && status !== 'revoked';
    const assignCmd = agent.assign_command || agent.plugin_command;
    const isAway = agent.project_id !== project.project.id;
    return `<div class="agent-modal-row">
      <span class="status-dot ${statusClass}" title="${statusLabel}"></span>
      <div class="agent-main">
        <div class="agent-name-line">
          <span class="agent-name">${esc(agent.name)}</span>
          ${isAway ? `<span class="agent-from">from ${esc(agent.project_name)}</span>` : ''}
          ${assignedCount > 0 ? `<span class="agent-task-count">${assignedCount} task${assignedCount > 1 ? 's' : ''}</span>` : ''}
        </div>
        <div class="agent-meta">${esc(agent.token_prefix)} · ${esc(permissionsSummary(agent.permissions))}</div>
        ${!canStart && !agent.revoked ? `<div class="agent-bind"><span class="muted tiny">Bind this chat:</span><code>/${esc(assignCmd)} ${esc(project.project.name)}</code><button class="btn btn-xs" type="button" data-action="copy-text" data-text="/${esc(assignCmd)} ${esc(project.project.name)}">${icon('copy')} Copy</button></div>` : ''}
      </div>
      ${canManage ? `<div class="agent-actions">
        <button class="btn btn-sm" type="button" data-action="edit-agent" data-id="${esc(agent.id)}">${icon('settings')}</button>
        ${agent.revoked ? '' : `<button class="btn btn-sm" type="button" data-action="rotate-agent-confirm" data-id="${esc(agent.id)}">${icon('key')}</button>
        ${canStart ? `<button class="btn btn-sm btn-primary" type="button" data-action="start-agent-task" data-agent="${esc(agent.name)}">${icon('play')} Start</button>` : ''}
        <button class="btn btn-sm btn-danger" type="button" data-action="revoke-agent" data-id="${esc(agent.id)}">${icon('trash')}</button>`}
      </div>` : ''}
    </div>`;
  }).join('');

  openModal(`${modalHead('Agents', project.project.name)}<div class="modal-body col">
    <div class="warn-box">Agents are account-wide by default: one OpenCode client can switch a session between any projects you own or belong to. Tick <span class="strong">Restrict</span> to keep a bot locked to this project. Tokens are shown only once; use <span class="strong">New token</span> to rotate.</div>
    <div class="panel" style="box-shadow:none">${rows || '<div class="panel-body muted">No agents yet.</div>'}</div>
    ${canManage ? `<div class="divider"></div>
      <form data-form="create-agent" class="col">
        <div class="field"><label>New agent</label><input class="input" name="name" placeholder="e.g. OpenCode builder" required /></div>
        <div><div class="small strong" style="margin-bottom:7px">Permissions</div>${permissionChecks({ read: true, move_tasks: true, edit_tasks: true, comment: true, ask_questions: true, complete_tasks: true }, '', true)}</div>
        <div class="form-actions"><button class="btn btn-primary" type="submit">${icon('bot')} Create agent token</button></div>
      </form>` : ''}
  </div>`, 'medium');
}

async function openWorkspaceAgentsModal() {
  const data = await api('/workspace/agents');
  state.workspaceAgents = data.agents || [];
  const rows = state.workspaceAgents.map((agent) => {
    const status = agent.status || 'offline';
    const statusLabel = status === 'online' ? 'Online' : status === 'idle' ? 'Idle' : status === 'revoked' ? 'Revoked' : 'Offline';
    const statusClass = status === 'online' ? 'status-online' : status === 'idle' ? 'status-idle' : status === 'revoked' ? 'status-revoked' : 'status-offline';
    return `<div class="agent-modal-row">
      <span class="status-dot ${statusClass}" title="${statusLabel}"></span>
      <span class="agent-name">${esc(agent.name)}</span>
      <span class="agent-meta">${esc(agent.token_prefix)} · ${esc(permissionsSummary(agent.permissions))}</span>
      <div class="agent-actions">
        <button class="btn btn-sm" type="button" data-action="edit-workspace-agent" data-id="${esc(agent.id)}">${icon('settings')}</button>
        ${agent.revoked ? '' : `<button class="btn btn-sm" type="button" data-action="rotate-workspace-agent-confirm" data-id="${esc(agent.id)}">${icon('key')}</button>
        <button class="btn btn-sm btn-danger" type="button" data-action="revoke-workspace-agent" data-id="${esc(agent.id)}">${icon('trash')}</button>`}
      </div>
    </div>`;
  }).join('');

  openModal(`${modalHead('Workspace tokens', 'OpenCode access across projects')}<div class="modal-body col">
    <div class="warn-box">One workspace token gives OpenCode access to every project you own or belong to. It follows your project membership automatically. Tokens are shown only once; rotate one to replace an installed plugin.</div>
    <div class="panel" style="box-shadow:none">${rows || '<div class="panel-body muted">No workspace tokens yet.</div>'}</div>
    <div class="divider"></div>
    <form data-form="create-workspace-agent" class="col">
      <div class="field"><label>New workspace token</label><input class="input" name="name" placeholder="e.g. OpenCode this laptop" required /></div>
      <div><div class="small strong" style="margin-bottom:7px">Permissions</div>${permissionChecks({ read: true, move_tasks: true, edit_tasks: true, comment: true, ask_questions: true, complete_tasks: true })}</div>
      <div class="form-actions"><button class="btn btn-primary" type="submit">${icon('bot')} Create workspace token</button></div>
    </form>
  </div>`, 'medium');
}

function openEditWorkspaceAgentModal(agentId) {
  const agent = state.workspaceAgents.find((item) => item.id === agentId);
  if (!agent) return;
  openModal(`${modalHead('Workspace token permissions', agent.name)}
    <form data-form="update-workspace-agent" data-id="${esc(agent.id)}">
      <div class="modal-body col">
        <div class="field"><label>Name</label><input class="input" name="name" value="${esc(agent.name)}" required /></div>
        ${permissionChecks(agent.permissions)}
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">Save permissions</button></div>
    </form>`);
}

function openEditAgentModal(agentId) {
  const project = state.projectData;
  const agent = project?.agents.find((item) => item.id === agentId);
  if (!agent) return;
  openModal(`${modalHead(`Agent permissions`, agent.name)}
    <form data-form="update-agent" data-id="${esc(agent.id)}">
      <div class="modal-body col">
        <div class="field"><label>Name</label><input class="input" name="name" value="${esc(agent.name)}" required /></div>
        ${permissionChecks(agent.permissions, '', true)}
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">Save permissions</button></div>
    </form>`);
}

function showAgentToken(data, agentName = 'Agent') {
  state.pendingPlugin = data.plugin || null;
  state.pendingPluginMeta = data.plugin
    ? {
        server: data.plugin_server || 'agent_tasks',
        command: data.plugin_command || 'next-task',
        installPath: data.plugin_install_path || '.opencode/plugins/agent-tasks/index.ts',
      }
    : null;
  const token = data.token || '';
  const meta = state.pendingPluginMeta;
  const globalPath = meta ? meta.installPath.replace(/^\.opencode/, '~/.config/opencode') : '';
  openModal(`${modalHead('OpenCode token created', agentName)}<div class="modal-body col">
    <div class="warn-box">Copy the token now. It is not stored in plaintext and cannot be shown again. Rotating the agent creates a new one.</div>
    <div class="field"><label>Token</label><div class="token-box"><input class="input" readonly value="${esc(token)}" /><button class="btn" type="button" data-action="copy-token" data-token="${esc(token)}">${icon('copy')} Copy</button></div></div>
    <div class="field"><label>OpenCode plugin</label>
      <button class="btn btn-primary" type="button" data-action="download-plugin" ${state.pendingPlugin ? '' : 'disabled'}>${icon('download')} Download plugin (index.ts)</button>
      <p class="note">Save as <span class="mono">${esc(meta?.installPath || '.opencode/plugins/agent-tasks/index.ts')}</span> in a project (or <span class="mono">${esc(globalPath || '~/.config/opencode/plugins/agent-tasks/index.ts')}</span> globally), then reload OpenCode. The plugin registers the <span class="mono">${esc(meta?.server || 'agent_tasks')}</span> MCP server and the <span class="mono">/${esc(meta?.command || 'next-task')}</span> command. Workspace tokens can work across projects; project tokens stay scoped to one project.</p>
    </div>
    <div class="field"><label>Manual MCP config</label><div class="code-block">${esc(`URL: ${location.origin}/mcp\nHeader: Authorization: Bearer ${token}\nProtocol: legacy (or auto)`)}</div></div>
  </div><div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Done</button></div>`, 'medium');
}

/* ------------------------------------------------------------------ */
/* Task modal                                                          */
/* ------------------------------------------------------------------ */

async function renderTaskRoute(taskId) {
  const data = await api(`/tasks/${taskId}`);
  await loadProject(data.task.project_id);
  renderProjectView();
  state.taskData = data;
  state.taskId = taskId;
  renderTaskModal();
}

async function openTask(taskId) {
  try {
    closeModal();
    const data = await api(`/tasks/${taskId}`);
    if (!state.projectData || state.projectData.project.id !== data.task.project_id) {
      await loadProject(data.task.project_id);
      if (state.currentRoute === '/' || state.currentRoute.startsWith('/projects/')) renderProjectView();
    }
    state.taskData = data;
    state.taskId = taskId;
    renderTaskModal();
  } catch (error) { toast(error.message, 'error'); }
}

async function refreshTaskModal() {
  if (!state.taskId) return;
  const data = await api(`/tasks/${state.taskId}`);
  state.taskData = data;
  renderTaskModal();
}

function renderTaskModal() {
  const data = state.taskData;
  const project = state.projectData;
  if (!data || !project) return;
  const task = data.task;
  const list = project.lists.find((item) => item.id === task.list_id);
  const blocked = list?.kind === 'blocked';
  const listOptions = project.lists.map((item) => `<option value="${esc(item.id)}" ${item.id === task.list_id ? 'selected' : ''}>${esc(item.name)}</option>`).join('');
  const memberOptions = project.members.map((member) => `<option value="${esc(member.id)}" ${member.id === task.assignee_id ? 'selected' : ''}>${esc(member.display_name)}</option>`).join('');
  const agentOptions = project.agents.filter((agent) => !agent.revoked).map((agent) => `<option value="${esc(agent.id)}" ${agent.id === task.assignee_agent_id ? 'selected' : ''}>${esc(agent.name)}</option>`).join('');
  const blockedBy = (task.blocked_by || []).map((value) => taskTitleById(project.tasks, value));

  const comments = data.comments.map((comment) => {
    const screenshots = comment.screenshots || [];
    const shotsHtml = screenshots.length
      ? `<div class="comment-shots">${screenshots.map((ss) => `<a href="/api/screenshots/${comment.id}/${ss.filename}" target="_blank" class="comment-shot"><img src="/api/screenshots/${comment.id}/${ss.filename}" alt="${esc(ss.filename)}" loading="lazy" /></a>`).join('')}</div>`
      : '';
    return `<div class="comment">
      ${avatar(comment.author_name, comment.author_type === 'agent' ? 'agent' : '')}
      <div class="grow"><div class="head"><span class="author">${esc(comment.author_name)}</span>${comment.author_type === 'agent' ? '<span class="badge blue">agent</span>' : ''}<span class="time">${fmtAgo(comment.created_at)}</span></div>
      <div class="text">${nl2br(comment.body)}</div>${shotsHtml}</div>
    </div>`;
  }).join('');

  const questions = data.questions.map((question) => `<div class="question-item">
    <div class="q-head">${avatar(question.author_name, question.author_type === 'agent' ? 'agent' : '')}<span class="small strong">${esc(question.author_name)}</span>${question.status === 'open' ? '<span class="badge orange">open</span>' : '<span class="badge green">answered</span>'}<span class="tiny faint" style="margin-left:auto">${fmtAgo(question.created_at)}</span></div>
    <div class="q-body">${nl2br(question.body)}</div>
    ${question.answer ? `<div class="q-answer">${nl2br(question.answer)}<div class="tiny faint" style="margin-top:4px">— ${esc(question.answered_by || '')}, ${fmtAgo(question.answered_at)}</div></div>` : `<form class="q-form" data-form="task-answer" data-id="${esc(question.id)}"><input class="input" name="answer" placeholder="Answer this question..." required /><button class="btn btn-sm btn-primary" type="submit">Answer</button></form>`}
  </div>`).join('');

  const activities = data.activities.map((activity) => `<div class="activity"><span class="a-dot"></span><span><span class="strong" style="color:var(--text-soft)">${esc(activity.actor_name)}</span> ${esc(activity.action.replaceAll('_', ' '))}${activity.detail ? ` · ${esc(activity.detail)}` : ''}</span><span class="a-time">${fmtAgo(activity.created_at)}</span></div>`).join('');

  const html = `${modalHead(task.title, `${project.project.name} · ${list?.name || 'Unknown list'}`)}
    <div class="task-layout">
      <div class="task-main">
        <input class="task-title-input" id="task-title" value="${esc(task.title)}" aria-label="Task title" />
        <textarea class="task-desc-input" id="task-desc" aria-label="Task description" placeholder="Add a description...">${esc(task.description)}</textarea>

        <div class="task-section">
          <div class="task-section-head"><h3>Comments</h3><span class="tiny faint">${data.comments.length}</span></div>
          ${comments || '<p class="note">No comments yet.</p>'}
          <form class="comment-form" data-form="task-comment" data-id="${esc(task.id)}">
            <textarea class="textarea" name="body" placeholder="Write a comment..." required></textarea>
            <button class="btn btn-primary" type="submit">Send</button>
          </form>
        </div>

        <div class="task-section">
          <div class="task-section-head"><h3>Questions</h3><span class="tiny faint">${data.questions.filter((question) => question.status === 'open').length} open</span></div>
          ${questions || '<p class="note">No questions. Agents can ask questions when they are blocked on a decision.</p>'}
          <form class="comment-form" data-form="task-question" data-id="${esc(task.id)}">
            <textarea class="textarea" name="body" placeholder="Ask a question on this task..." required></textarea>
            <button class="btn" type="submit">${icon('help')} Ask</button>
          </form>
        </div>

        <div class="task-section">
          <div class="task-section-head"><h3>Activity</h3></div>
          <div class="scroll-y">${activities || '<p class="note">No activity yet.</p>'}</div>
        </div>
      </div>

      <div class="task-side">
        <div class="side-field"><label>List</label><select class="select" data-task-field="list_id">${listOptions}</select></div>
        <div class="side-field"><label>Assignee</label><select class="select" data-task-field="assignee_id"><option value="">Unassigned</option>${memberOptions}</select></div>
        <div class="side-field"><label>Agent</label><select class="select" data-task-field="assignee_agent_id"><option value="">No agent</option>${agentOptions}</select></div>
        <div class="side-field"><label>Due date</label><input class="input" type="date" data-task-field="due_date" value="${task.due_date ? esc(String(task.due_date).slice(0, 10)) : ''}" /></div>
        <div class="divider" style="margin:2px 0"></div>
        <div class="meta-box">
          <div class="meta-row"><span class="k">Created</span><span class="v">${fmtAgo(task.created_at)}</span></div>
          <div class="meta-row"><span class="k">Updated</span><span class="v">${fmtAgo(task.updated_at)}</span></div>
          <div class="meta-row"><span class="k">Created by</span><span class="v">${esc(task.creator_name || '—')}</span></div>
          <div class="meta-row"><span class="k">Task ID</span><span class="v mono tiny">${esc(task.id)}</span></div>
        </div>
        ${blocked ? `<div class="warn-box"><div class="strong" style="margin-bottom:3px">Blocked</div>${esc(task.blocked_reason || 'No reason recorded.')}${blockedBy.length ? `<div class="tiny" style="margin-top:5px">Blocked by: ${esc(blockedBy.join(', '))}</div>` : ''}<button class="btn btn-sm" style="margin-top:8px" type="button" data-action="unblock-task" data-id="${esc(task.id)}">${icon('refresh')} Unblock</button></div>` : ''}
        <div style="margin-top:auto"><button class="btn btn-danger btn-block" type="button" data-action="delete-task" data-id="${esc(task.id)}">${icon('trash')} Delete task</button></div>
      </div>
    </div>`;

  openModal(html, 'wide');

  const titleInput = document.getElementById('task-title');
  const descInput = document.getElementById('task-desc');
  if (titleInput) {
    titleInput.addEventListener('blur', async () => {
      const value = titleInput.value.trim();
      if (!value || value === task.title) return;
      try { await api(`/tasks/${task.id}`, { method: 'PATCH', body: { title: value } }); await refreshTaskModal(); await refreshBootstrap(); }
      catch (error) { toast(error.message, 'error'); titleInput.value = task.title; }
    });
    titleInput.addEventListener('keydown', (event) => { if (event.key === 'Enter') { event.preventDefault(); titleInput.blur(); } });
  }
  if (descInput) {
    descInput.addEventListener('blur', async () => {
      const value = descInput.value;
      if (value === task.description) return;
      try { await api(`/tasks/${task.id}`, { method: 'PATCH', body: { description: value } }); await refreshTaskModal(); }
      catch (error) { toast(error.message, 'error'); descInput.value = task.description; }
    });
  }
}

async function closeTaskModal() {
  const projectId = state.projectData?.project?.id || state.taskData?.task?.project_id;
  state.taskId = null;
  state.taskData = null;
  closeModal();
  if (projectId) {
    if (location.hash.startsWith('#/tasks/')) location.hash = `#/projects/${projectId}`;
    else if (state.currentRoute.startsWith('/projects/')) {
      try { await loadProject(projectId); renderProjectView(); } catch { /* ignore */ }
    }
  }
  if (state.currentRoute === '/questions') renderQuestionsView();
}

/* ------------------------------------------------------------------ */
/* Questions                                                           */
/* ------------------------------------------------------------------ */

async function renderQuestionsView() {
  setPage('Questions', 'Workspace');
  const data = await api(`/questions?status=${encodeURIComponent(state.questionStatus)}`);
  state.questions = data.questions || [];
  const tabs = `<div class="tabs">
    <button class="tab ${state.questionStatus === 'open' ? 'active' : ''}" type="button" data-action="question-tab" data-status="open">Open</button>
    <button class="tab ${state.questionStatus === 'answered' ? 'active' : ''}" type="button" data-action="question-tab" data-status="answered">Answered</button>
  </div>`;

  const cards = state.questions.map((question) => `<div class="question-card">
    <div class="row-wrap">
      ${question.status === 'open' ? '<span class="badge orange"><span class="dot"></span>open</span>' : '<span class="badge green">answered</span>'}
      <a class="small link" href="#/projects/${esc(question.project_id)}">${esc(question.project_name)}</a>
      <span class="faint tiny">/</span>
      <button class="btn btn-ghost btn-xs" type="button" data-action="open-task" data-id="${esc(question.task_id)}">${esc(question.task_title)}</button>
      <span class="tiny faint" style="margin-left:auto">${fmtAgo(question.created_at)}</span>
    </div>
    <div class="q-text">${nl2br(question.body)}</div>
    <div class="row tiny faint">asked by ${esc(question.author_name)}${question.author_type === 'agent' ? ' (agent)' : ''}</div>
    ${question.answer ? `<div class="answer-box"><div class="answer-text">${nl2br(question.answer)}</div><div class="tiny faint" style="margin-top:4px">— ${esc(question.answered_by || '')}, ${fmtAgo(question.answered_at)}</div></div>` : `<form class="inline-form" data-form="question-answer" data-id="${esc(question.id)}"><input class="input" name="answer" placeholder="Type an answer..." required /><button class="btn btn-primary" type="submit">Answer</button></form>`}
  </div>`).join('');

  const content = `<div class="content">
    <div class="page-head"><div><div class="page-title"><h1>Questions</h1></div>
      <p>Agents can ask questions when they need a decision. Answering unblocks their work.</p></div></div>
    ${tabs}
    <div class="panel">${cards || emptyState('help', state.questionStatus === 'open' ? 'No open questions' : 'No answered questions', 'Agent questions and their answers will appear here.')}</div>
  </div>`;
  document.getElementById('app').innerHTML = shellHtml(content, '#/questions');
}

/* ------------------------------------------------------------------ */
/* Notifications                                                       */
/* ------------------------------------------------------------------ */

async function renderNotifications() {
  setPage('Notifications', 'Workspace');
  const data = await api('/notifications');
  state.notifications = data.notifications || [];
  state.unread = data.unread || 0;
  const kindIcon = { task: 'board', question: 'help', project: 'users' };
  const rows = state.notifications.map((notification) => `<div class="list-item ${notification.is_read ? '' : 'unread'}">
    <div class="icon-wrap">${icon(kindIcon[notification.kind] || 'bell')}</div>
    <div class="body">
      <div class="row"><div class="title grow">${esc(notification.title)}</div>${notification.is_read ? '' : '<span class="unread-dot"></span>'}</div>
      <div class="text">${esc(notification.body)}</div>
      <div class="meta"><span>${fmtAgo(notification.created_at)}</span><span class="badge">${esc(notification.kind)}</span>
        ${notification.link ? `<a class="link" href="${esc(notification.link)}" data-action="notification-open" data-id="${esc(notification.id)}" data-link="${esc(notification.link)}">Open</a>` : ''}
      </div>
    </div>
  </div>`).join('');

  const content = `<div class="content">
    <div class="page-head"><div><div class="page-title"><h1>Notifications</h1></div>
      <p>Task status changes and agent questions you are subscribed to.</p></div>
      ${state.unread ? `<button class="btn" type="button" data-action="mark-all-read">${icon('check')} Mark all read</button>` : ''}
    </div>
    <div class="panel">${rows || emptyState('bell', 'No notifications', 'Status changes and questions will show up here.')}</div>
    <p class="note" style="margin-top:12px">Manage delivery in <a class="link" href="#/settings">Settings</a>.</p>
  </div>`;
  document.getElementById('app').innerHTML = shellHtml(content, '#/notifications');
  updateBadges();
}

/* ------------------------------------------------------------------ */
/* Settings                                                            */
/* ------------------------------------------------------------------ */

function renderSettingsView() {
  setPage('Settings', 'Workspace');
  const user = state.user;
  const content = `<div class="content" style="max-width:820px">
    <div class="page-head"><div><div class="page-title"><h1>Settings</h1></div><p>Your profile, notifications and OpenCode access.</p></div></div>

    <div class="panel" style="margin-bottom:14px">
      <div class="panel-head"><h2>Profile</h2></div>
      <form class="panel-body col" data-form="settings-profile">
        <div class="grid-2">
          <div class="field"><label>Display name</label><input class="input" name="display_name" value="${esc(user.display_name)}" required /></div>
          <div class="field"><label>Username</label><input class="input" value="@${esc(user.username)}" disabled /></div>
        </div>
        <div class="form-actions"><button class="btn btn-primary" type="submit">Save profile</button></div>
      </form>
    </div>

    <div class="panel" style="margin-bottom:14px">
      <div class="panel-head"><h2>Notifications</h2></div>
      <form class="panel-body col" data-form="settings-notifications">
        <label class="spread" style="gap:20px;align-items:flex-start">
          <span><span class="strong">Task updates</span><div class="note">Moves, assignments, comments and blocked tasks.</div></span>
          <span class="switch"><input type="checkbox" name="notify_task_updates" ${user.notify_task_updates ? 'checked' : ''} /></span>
        </label>
        <div class="divider" style="margin:6px 0"></div>
        <label class="spread" style="gap:20px;align-items:flex-start">
          <span><span class="strong">Questions</span><div class="note">When an agent or teammate asks a question.</div></span>
          <span class="switch"><input type="checkbox" name="notify_questions" ${user.notify_questions ? 'checked' : ''} /></span>
        </label>
        <div class="divider" style="margin:6px 0"></div>
        <label class="spread" style="gap:20px;align-items:flex-start">
          <span><span class="strong">Browser notifications</span><div class="note">Show desktop notifications while the board is open. Requires browser permission.</div></span>
          <span class="switch"><input type="checkbox" name="notify_browser" ${user.notify_browser ? 'checked' : ''} /></span>
        </label>
        ${'Notification' in window ? `<div class="divider" style="margin:6px 0"></div><div class="row" style="color:var(--muted);font-size:11px"><span>Permission status:</span><span class="strong" style="color:${Notification.permission === 'granted' ? 'var(--green)' : Notification.permission === 'denied' ? 'var(--red)' : 'var(--orange)'}">${Notification.permission}</span></div>` : ''}
        <div class="form-actions"><button class="btn btn-primary" type="submit">Save notifications</button></div>
      </form>
    </div>

    <div class="panel" style="margin-bottom:14px">
      <div class="panel-head"><h2>Password</h2></div>
      <form class="panel-body col" data-form="settings-password">
        <div class="grid-2">
          <div class="field"><label>New password</label><input class="input" type="password" name="password" minlength="8" required autocomplete="new-password" /></div>
          <div class="field"><label>Confirm password</label><input class="input" type="password" name="confirm" minlength="8" required autocomplete="new-password" /></div>
        </div>
        <div class="form-actions"><button class="btn btn-primary" type="submit">Change password</button></div>
      </form>
    </div>

    <div class="panel">
      <div class="panel-head"><h2>OpenCode integration</h2><span class="badge accent">MCP</span></div>
      <div class="panel-body col">
        <p class="note">Create one workspace token to connect OpenCode to every project you can access. Install the plugin once; the agent calls <span class="mono">list_projects</span> and works across boards. Project-scoped agent tokens are still available under each project's <span class="strong">Agents</span> panel for restricted bots.</p>
        <div class="code-block">Workspace workflow:
1. list_projects -> see accessible boards
2. next_task -> claim work (optionally per project)
3. ask_question + block_task -> wait for a human answer
4. complete_task -> move to Done</div>
        <div class="row">
          <button class="btn btn-primary" type="button" data-action="workspace-agents">${icon('bot')} Workspace tokens</button>
          <button class="btn" type="button" data-action="go-projects">${icon('board')} Projects</button>
          <button class="btn btn-ghost btn-danger" type="button" data-action="logout">${icon('logout')} Sign out</button>
        </div>
      </div>
    </div>
  </div>`;
  document.getElementById('app').innerHTML = shellHtml(content, '#/settings');
}

/* ------------------------------------------------------------------ */
/* Admin                                                               */
/* ------------------------------------------------------------------ */

async function renderAdminView(force = false) {
  if (!state.adminData || force) {
    state.adminData = await api('/admin/overview');
  }
  renderAdminPage();
}

function adminTabs() {
  const tabs = [['overview', 'Overview'], ['users', 'Users'], ['projects', 'Projects'], ['agents', 'Agents'], ['settings', 'Settings'], ['activity', 'Activity']];
  return `<div class="tabs">${tabs.map(([key, label]) => `<button class="tab ${state.adminTab === key ? 'active' : ''}" type="button" data-action="admin-tab" data-tab="${key}">${label}</button>`).join('')}</div>`;
}

function renderAdminPage() {
  const data = state.adminData;
  if (!data) return;
  setPage('Admin panel', 'Administration');
  const stats = data.stats;
  let body = '';

  if (state.adminTab === 'overview') {
    const activities = data.activities.slice(0, 14).map((activity) => `<div class="activity"><span class="a-dot"></span><span><span class="strong" style="color:var(--text-soft)">${esc(activity.actor_name)}</span> ${esc(activity.action.replaceAll('_', ' '))}${activity.detail ? ` · ${esc(activity.detail)}` : ''}</span><span class="a-time">${fmtAgo(activity.created_at)}</span></div>`).join('');
    body = `<div class="stat-grid" style="margin-bottom:18px">
      <div class="stat"><div class="label">Users</div><div class="value">${stats.users}</div><div class="hint">${stats.active_users} active</div></div>
      <div class="stat"><div class="label">Projects</div><div class="value">${stats.projects}</div><div class="hint">boards</div></div>
      <div class="stat"><div class="label">Tasks</div><div class="value">${stats.tasks}</div><div class="hint">${stats.done_tasks} done · ${stats.blocked_tasks} blocked</div></div>
      <div class="stat"><div class="label">Open questions</div><div class="value" style="${stats.open_questions ? 'color:var(--orange)' : ''}">${stats.open_questions}</div><div class="hint">waiting</div></div>
      <div class="stat"><div class="label">Agents</div><div class="value">${stats.agents}</div><div class="hint">active tokens</div></div>
    </div>
    <div class="panel"><div class="panel-head"><h2>Recent activity</h2><span class="small faint">all projects</span></div><div class="panel-body scroll-y">${activities || '<p class="note">No activity yet.</p>'}</div></div>`;
  }

  if (state.adminTab === 'users') {
    const rows = data.users.map((user) => `<tr>
      <td><div class="row">${avatar(user.display_name, user.role === 'admin' ? 'accent' : '')}<div><div class="strong">${esc(user.display_name)}</div><div class="tiny faint">@${esc(user.username)}</div></div></div></td>
      <td>${roleBadge(user.role)}</td>
      <td>${user.is_active ? '<span class="badge green"><span class="dot"></span>active</span>' : '<span class="badge red">disabled</span>'}</td>
      <td class="mono tiny">${user.project_count}</td>
      <td class="tiny faint">${fmtAgo(user.created_at)}</td>
      <td><div class="actions"><button class="btn btn-sm" type="button" data-action="edit-user" data-id="${esc(user.id)}">Edit</button>
        <button class="btn btn-sm ${user.is_active ? 'btn-danger' : ''}" type="button" data-action="toggle-user" data-id="${esc(user.id)}" data-active="${user.is_active ? '1' : '0'}">${user.is_active ? 'Disable' : 'Enable'}</button></div></td>
    </tr>`).join('');
    body = `<div class="panel"><div class="table-wrap"><table class="table">
      <thead><tr><th>User</th><th>Role</th><th>Status</th><th>Projects</th><th>Created</th><th></th></tr></thead>
      <tbody>${rows}</tbody></table></div></div>`;
  }

  if (state.adminTab === 'projects') {
    const rows = data.projects.map((project) => `<tr>
      <td><a class="strong link" href="#/projects/${esc(project.id)}">${esc(project.name)}</a><div class="tiny faint">${esc(project.description || 'No description')}</div></td>
      <td>${esc(project.owner_name)}</td>
      <td class="mono tiny">${project.member_count}</td>
      <td class="mono tiny">${project.task_count}</td>
      <td>${project.open_questions ? `<span class="badge orange">${project.open_questions}</span>` : '<span class="faint">0</span>'}</td>
      <td class="tiny faint">${fmtAgo(project.created_at)}</td>
    </tr>`).join('');
    body = `<div class="panel"><div class="table-wrap"><table class="table">
      <thead><tr><th>Project</th><th>Owner</th><th>Members</th><th>Tasks</th><th>Questions</th><th>Created</th></tr></thead>
      <tbody>${rows}</tbody></table></div></div>`;
  }

  if (state.adminTab === 'agents') {
    const rows = data.agents.map((agent) => `<tr>
      <td><div class="row"><div class="avatar agent ${agent.revoked ? '' : 'accent'}">${esc(initials(agent.name))}</div><div><div class="strong">${esc(agent.name)}</div><div class="tiny faint mono">${esc(agent.token_prefix)}</div></div></div></td>
      <td><span class="small">${esc(agent.project_name)}</span><div class="tiny faint">${esc(permissionsSummary(agent.permissions))}</div></td>
      <td>${agent.revoked ? '<span class="badge red">revoked</span>' : '<span class="badge green">active</span>'}</td>
      <td class="tiny faint">${agent.last_used_at ? fmtAgo(agent.last_used_at) : 'never'}</td>
      <td><div class="actions">
        ${agent.revoked ? '' : `<button class="btn btn-sm" type="button" data-action="rotate-agent-confirm" data-id="${esc(agent.id)}">${icon('key')} New token</button>
        <button class="btn btn-sm btn-danger" type="button" data-action="revoke-agent" data-id="${esc(agent.id)}">Revoke</button>`}
      </div></td>
    </tr>`).join('');
    body = `<div class="warn-box" style="margin-bottom:14px">Agent tokens are scoped to one project. <span class="strong">New token</span> rotates the token and shows a preconfigured OpenCode plugin to download. Install each project's plugin in its own folder; they can coexist on one device. The token is shown only once.</div>
      <div class="panel"><div class="table-wrap"><table class="table">
      <thead><tr><th>Agent</th><th>Project / permissions</th><th>Status</th><th>Last used</th><th></th></tr></thead>
      <tbody>${rows || '<tr><td colspan="5" class="muted">No agents yet.</td></tr>'}</tbody></table></div></div>`;
  }

  if (state.adminTab === 'settings') {
    body = `<div class="panel" style="max-width:640px"><div class="panel-head"><h2>Instance settings</h2></div>
      <form class="panel-body col" data-form="admin-settings">
        <div class="field"><label>Instance name</label><input class="input" name="instance_name" value="${esc(data.settings.instance_name)}" required /></div>
        <label class="spread" style="gap:20px;align-items:flex-start"><span><span class="strong">Allow agents to create tasks</span><div class="note">When disabled, agents can still work on existing tasks but the <span class="mono">create_task</span> tool is denied.</div></span><span class="switch"><input type="checkbox" name="allow_agent_task_creation" ${data.settings.allow_agent_task_creation ? 'checked' : ''} /></span></label>
        <div class="form-actions"><button class="btn btn-primary" type="submit">Save settings</button></div>
      </form></div>`;
  }

  if (state.adminTab === 'activity') {
    const activities = data.activities.map((activity) => `<div class="list-item"><div class="icon-wrap">${icon('clock')}</div><div class="body"><div class="title">${esc(activity.actor_name)} ${esc(activity.action.replaceAll('_', ' '))}</div><div class="text">${esc(activity.detail)}</div><div class="meta"><span>${fmtAgo(activity.created_at)}</span><span class="mono tiny">${esc(activity.project_id)}</span></div></div></div>`).join('');
    body = `<div class="panel">${activities || emptyState('clock', 'No activity yet', 'Actions in the workspace will appear here.')}</div>`;
  }

  const content = `<div class="content">
    <div class="page-head"><div><div class="page-title"><h1>Admin panel</h1><span class="badge accent">${esc(state.user.username)}</span></div>
      <p>Manage accounts, projects, agent tokens and instance configuration.</p></div>
      <div class="row-wrap">
        <button class="btn" type="button" data-action="admin-new-user">${icon('plus')} New user</button>
        <button class="btn btn-primary" type="button" data-action="admin-new-agent">${icon('bot')} Generate agent token</button>
      </div></div>
    ${adminTabs()}
    ${body}
  </div>`;
  document.getElementById('app').innerHTML = shellHtml(content, '#/admin');
}

function openAdminUserModal(userId = '') {
  const user = state.adminData?.users.find((item) => item.id === userId);
  openModal(`${modalHead(user ? `Edit user` : 'New user', user ? `@${user.username}` : 'Create an account')}
    <form data-form="${user ? 'admin-edit-user' : 'admin-create-user'}" data-id="${esc(userId)}">
      <div class="modal-body col">
        ${user ? '' : `<div class="field"><label>Username</label><input class="input" name="username" required autocomplete="off" /></div>`}
        <div class="form-grid">
          <div class="field"><label>Display name</label><input class="input" name="display_name" value="${esc(user?.display_name || '')}" required /></div>
          <div class="field"><label>Role</label><select class="select" name="role"><option value="user" ${user?.role !== 'admin' ? 'selected' : ''}>User</option><option value="admin" ${user?.role === 'admin' ? 'selected' : ''}>Admin</option></select></div>
        </div>
        <div class="field"><label>${user ? 'Reset password (optional)' : 'Initial password'}</label><input class="input" type="password" name="password" minlength="8" ${user ? '' : 'required'} autocomplete="new-password" placeholder="${user ? 'Leave blank to keep current' : 'At least 8 characters'}" /></div>
        ${user ? `<label class="check"><input type="checkbox" name="is_active" ${user.is_active ? 'checked' : ''} /><span>Account is active</span></label>` : ''}
        ${user ? '' : '<p class="note">Share the initial password with the user. They can change it in Settings.</p>'}
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">${user ? 'Save user' : 'Create user'}</button></div>
    </form>`);
}

function openAdminAgentModal() {
  const data = state.adminData;
  if (!data) return;
  const projectOptions = data.projects.map((project) => `<option value="${esc(project.id)}">${esc(project.name)} (${esc(project.owner_name)})</option>`).join('');
  const ownerOptions = data.users.filter((user) => user.is_active).map((user) => `<option value="${esc(user.id)}">${esc(user.display_name)} (@${esc(user.username)})</option>`).join('');
  openModal(`${modalHead('Generate OpenCode token', 'Create a project-scoped agent')}
    <form data-form="admin-create-agent">
      <div class="modal-body col">
        <div class="form-grid">
          <div class="field"><label>Project</label><select class="select" name="project_id" required>${projectOptions}</select></div>
          <div class="field"><label>Owner</label><select class="select" name="owner_id" required>${ownerOptions}</select></div>
        </div>
        <div class="field"><label>Agent name</label><input class="input" name="name" required placeholder="e.g. OpenCode builder" /></div>
        <div><div class="small strong" style="margin-bottom:7px">Permissions</div>${permissionChecks({ read: true, move_tasks: true, edit_tasks: true, comment: true, ask_questions: true, complete_tasks: true })}</div>
      </div>
      <div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">Generate token & plugin</button></div>
    </form>`, 'medium');
}

/* ------------------------------------------------------------------ */
/* Action and form handling                                            */
/* ------------------------------------------------------------------ */

async function handleAction(action, dataset) {
  switch (action) {
    case 'toggle-sidebar':
      document.getElementById('sidebar')?.classList.toggle('mobile-open');
      break;
    case 'close-modal':
      if (state.overlay?.querySelector('.task-layout')) {
        await closeTaskModal();
      } else {
        closeModal();
        if (state.taskId && state.taskData) renderTaskModal();
      }
      break;
    case 'open-task':
      await openTask(dataset.id);
      break;
    case 'new-project':
      openModal(`${modalHead('New project')}<form data-form="create-project"><div class="modal-body col">
        <div class="field"><label>Name</label><input class="input" name="name" required autofocus placeholder="e.g. Website rebuild" /></div>
        <div class="field"><label>Description</label><textarea class="textarea" name="description" placeholder="What is this project for?"></textarea></div>
        <p class="note">A Backlog, In Progress, Blocked and Done board is created automatically.</p>
      </div><div class="modal-foot"><button class="btn" type="button" data-action="close-modal">Cancel</button><button class="btn btn-primary" type="submit">Create project</button></div></form>`);
      break;
    case 'new-task':
      openCreateTaskModal();
      break;
    case 'add-task':
      openCreateTaskModal(dataset.list);
      break;
    case 'add-list':
      openListModal();
      break;
    case 'rename-list':
      openListModal(dataset.id);
      break;
    case 'delete-list': {
      const list = state.projectData?.lists.find((item) => item.id === dataset.id);
      confirmDialog(`Delete the list "${list?.name || ''}"? It must be empty.`, 'delete-list-confirm');
      state.pendingAction = { action: 'delete-list', id: dataset.id };
      break;
    }
    case 'delete-list-confirm': {
      const pending = state.pendingAction;
      if (!pending) break;
      await api(`/lists/${pending.id}`, { method: 'DELETE' });
      closeModal();
      await loadProject(state.projectData.project.id);
      renderProjectView();
      toast('List deleted', 'success');
      break;
    }
    case 'open-members':
      openMembersModal();
      break;
    case 'open-agents':
      openAgentsModal();
      break;
    case 'project-settings':
      openProjectSettings();
      break;
    case 'delete-project': {
      confirmDialog('Delete this project and all of its tasks, questions and agents?', 'delete-project-confirm');
      state.pendingAction = { action: 'delete-project', id: state.projectData.project.id };
      break;
    }
    case 'delete-project-confirm': {
      const id = state.pendingAction?.id || state.projectData?.project.id;
      await api(`/projects/${id}`, { method: 'DELETE' });
      closeModal();
      state.projectData = null;
      await refreshBootstrap();
      location.hash = '#/';
      toast('Project deleted', 'success');
      break;
    }
    case 'remove-member': {
      const projectId = state.projectData.project.id;
      await api(`/projects/${projectId}/members/${dataset.user}`, { method: 'DELETE' });
      await loadProject(projectId);
      openMembersModal();
      toast('Member removed', 'success');
      break;
    }
    case 'edit-agent':
      openEditAgentModal(dataset.id);
      break;
    case 'workspace-agents':
      await openWorkspaceAgentsModal();
      break;
    case 'edit-workspace-agent':
      openEditWorkspaceAgentModal(dataset.id);
      break;
    case 'rotate-workspace-agent-confirm': {
      const agent = state.workspaceAgents.find((item) => item.id === dataset.id);
      confirmDialog(`Rotate the workspace token "${agent?.name || 'this token'}"? The old token and installed plugin stop working immediately.`, 'rotate-workspace-agent-confirmed', 'Rotate token', false);
      state.pendingAction = { action: 'rotate-workspace-agent', id: dataset.id };
      break;
    }
    case 'rotate-workspace-agent-confirmed': {
      const id = state.pendingAction?.id;
      const agent = state.workspaceAgents.find((item) => item.id === id);
      if (id) {
        const result = await api(`/workspace/agents/${id}/rotate`, { method: 'POST' });
        showAgentToken(result, agent?.name || 'Workspace token');
      }
      break;
    }
    case 'revoke-workspace-agent': {
      const agent = state.workspaceAgents.find((item) => item.id === dataset.id);
      confirmDialog(`Revoke the workspace token "${agent?.name || 'this token'}"? Running agents will lose access immediately.`, 'revoke-workspace-agent-confirmed');
      state.pendingAction = { action: 'revoke-workspace-agent', id: dataset.id };
      break;
    }
    case 'revoke-workspace-agent-confirmed': {
      await api(`/workspace/agents/${state.pendingAction.id}`, { method: 'DELETE' });
      await openWorkspaceAgentsModal();
      toast('Workspace token revoked', 'success');
      break;
    }
    case 'rotate-agent-confirm': {
      const agent = state.projectData?.agents.find((item) => item.id === dataset.id) || state.adminData?.agents.find((item) => item.id === dataset.id);
      confirmDialog(`Rotate the token for "${agent?.name || 'this agent'}"? The old token and installed plugin stop working immediately. The new token and plugin are shown once.`, 'rotate-agent-confirmed', 'Rotate token', false);
      state.pendingAction = { action: 'rotate-agent', id: dataset.id };
      break;
    }
    case 'rotate-agent-confirmed': {
      const id = state.pendingAction?.id;
      if (id) await rotateAgent(id);
      break;
    }
    case 'revoke-agent': {
      const agent = state.projectData?.agents.find((item) => item.id === dataset.id) || state.adminData?.agents.find((item) => item.id === dataset.id);
      confirmDialog(`Revoke the token for "${agent?.name || 'this agent'}"? Running agents will lose access immediately.`, 'revoke-agent-confirm');
      state.pendingAction = { action: 'revoke-agent', id: dataset.id };
      break;
    }
    case 'revoke-agent-confirm': {
      await api(`/agents/${state.pendingAction.id}`, { method: 'DELETE' });
      closeModal();
      if (state.currentRoute.startsWith('/admin')) await renderAdminView(true);
      else if (state.projectData) { await loadProject(state.projectData.project.id); openAgentsModal(); }
      toast('Agent revoked', 'success');
      break;
    }
    case 'start-agent': {
      const agent = state.projectData?.agents.find((item) => item.id === dataset.id);
      if (!agent) return;
      const pluginCmd = agent.plugin_command || 'next-task';
      toast(`In OpenCode, run <code>/${pluginCmd}</code> (or <code>/next-task</code> with project filter) to start "${agent.name}"`, 'info', 8000);
      break;
    }
    case 'start-agent-task': {
      const agentName = dataset.agent;
      const agent = state.projectData?.agents.find((item) => item.name === agentName);
      const projectId = state.projectData?.project.id;
      if (!agent || !projectId) return;
      const btn = document.querySelector(`[data-action="start-agent-task"][data-agent="${esc(agentName)}"]`);
      if (btn) { btn.disabled = true; btn.textContent = 'Starting...'; }
      try {
        const result = await api(`/projects/${projectId}/start`, { method: 'POST', body: { agent_id: agent.id } });
        if (result.started) {
          toast(`Start signal sent to ${esc(agentName)}`, 'success');
        } else {
          toast(result.message, 'info', 9000);
        }
        await loadProject(projectId);
        renderProjectView();
      } catch (error) {
        toast(error.message, 'error');
      } finally {
        if (btn) { btn.disabled = false; btn.innerHTML = `${icon('play')} Start`; }
      }
      break;
    }
    case 'start-session': {
      const projectId = state.projectData?.project.id;
      const sessionId = dataset.session;
      if (!projectId || !sessionId) return;
      const btn = document.querySelector(`[data-action="start-session"][data-session="${esc(sessionId)}"]`);
      if (btn) { btn.disabled = true; btn.textContent = 'Starting...'; }
      try {
        const result = await api(`/projects/${projectId}/start`, { method: 'POST', body: { session_id: sessionId } });
        if (result.started) {
          toast('Start signal sent to the session', 'success');
        } else {
          toast(result.message, 'info', 9000);
        }
        await loadProject(projectId);
        renderProjectView();
      } catch (error) {
        toast(error.message, 'error');
      } finally {
        if (btn) { btn.disabled = false; btn.innerHTML = `${icon('play')} Start`; }
      }
      break;
    }
    case 'start-project': {
      const projectId = state.projectData?.project.id;
      if (!projectId) return;
      const btn = document.querySelector('[data-action="start-project"]');
      if (btn) { btn.disabled = true; btn.textContent = 'Starting...'; }
      try {
        const result = await api(`/projects/${projectId}/start`, { method: 'POST' });
        if (result.started) {
          toast(`Start signal sent to ${result.signaled} session${result.signaled === 1 ? '' : 's'}`, 'success');
        } else {
          toast(result.message, 'info', 9000);
        }
        await loadProject(projectId);
        renderProjectView();
      } catch (error) {
        toast(error.message, 'error');
      } finally {
        if (btn) { btn.disabled = false; btn.innerHTML = `${icon('play')} Start all`; }
      }
      break;
    }
    case 'download-plugin': {
      if (!state.pendingPlugin) return;
      const blob = new Blob([state.pendingPlugin], { type: 'text/typescript' });
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = 'index.ts';
      document.body.appendChild(link);
      link.click();
      link.remove();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
      break;
    }
    case 'copy-token':
      try { await navigator.clipboard.writeText(dataset.token || ''); toast('Token copied', 'success'); }
      catch { toast('Copy failed — select the token manually', 'error'); }
      break;
    case 'copy-text':
      try { await navigator.clipboard.writeText(dataset.text || ''); toast('Copied to clipboard', 'success'); }
      catch { toast('Copy failed — select the text manually', 'error'); }
      break;
    case 'detach-session': {
      const projectId = state.projectData?.project.id;
      const sessionId = dataset.session;
      if (!projectId || !sessionId) return;
      try {
        await api(`/projects/${projectId}/sessions/${encodeURIComponent(sessionId)}`, { method: 'DELETE' });
        toast('Session unbound from this project', 'success');
        await loadProject(projectId);
        renderProjectView();
      } catch (error) {
        toast(error.message, 'error');
      }
      break;
    }
    case 'unblock-task': {
      const task = state.taskData.task;
      const normal = state.projectData.lists.find((list) => list.kind === 'normal');
      const target = task.previous_list_id || normal?.id;
      if (!target) { toast('No target list found', 'error'); break; }
      await api(`/tasks/${task.id}/move`, { method: 'POST', body: { list_id: target } });
      await refreshTaskModal();
      toast('Task unblocked', 'success');
      break;
    }
    case 'delete-task': {
      confirmDialog('Delete this task with all comments, questions and activity?', 'delete-task-confirm');
      break;
    }
    case 'delete-task-confirm': {
      const id = state.taskId;
      await api(`/tasks/${id}`, { method: 'DELETE' });
      await closeTaskModal();
      toast('Task deleted', 'success');
      break;
    }
    case 'question-tab':
      state.questionStatus = dataset.status;
      await renderQuestionsView();
      break;
    case 'mark-all-read':
      await api('/notifications/read', { method: 'POST', body: { all: true } });
      await renderNotifications();
      await refreshBootstrap();
      break;
    case 'notification-open':
      await api('/notifications/read', { method: 'POST', body: { id: dataset.id } });
      state.unread = Math.max(0, state.unread - 1);
      if (dataset.link) location.hash = dataset.link.replace(/^#/, '');
      break;
    case 'admin-tab':
      state.adminTab = dataset.tab;
      renderAdminPage();
      break;
    case 'edit-user':
      openAdminUserModal(dataset.id);
      break;
    case 'toggle-user': {
      const active = dataset.active === '1';
      await api(`/admin/users/${dataset.id}`, { method: 'PATCH', body: { is_active: !active } });
      await renderAdminView(true);
      toast(active ? 'User disabled' : 'User enabled', 'success');
      break;
    }
    case 'admin-new-user':
      openAdminUserModal();
      break;
    case 'admin-new-agent':
      openAdminAgentModal();
      break;
    case 'go-projects':
      location.hash = '#/';
      break;
    case 'logout':
      try { await api('/auth/logout', { method: 'POST' }); } catch { /* ignore */ }
      state.user = null;
      state.projects = [];
      state.projectData = null;
      state.taskData = null;
      state.adminData = null;
      stopPolling();
      closeModal();
      location.hash = '';
      renderLogin();
      break;
    default:
      break;
  }
}

async function handleForm(formName, form) {
  const data = Object.fromEntries(new FormData(form).entries());
  switch (formName) {
    case 'login': {
      const result = await api('/auth/login', { method: 'POST', body: { username: data.username, password: data.password } });
      state.user = result.user;
      await boot();
      toast(`Welcome back, ${result.user.display_name}`, 'success');
      break;
    }
    case 'create-project': {
      const result = await api('/projects', { method: 'POST', body: data });
      closeModal();
      await refreshBootstrap();
      location.hash = `#/projects/${result.id}`;
      break;
    }
    case 'create-task': {
      const result = await api(`/projects/${state.projectData.project.id}/tasks`, { method: 'POST', body: {
        title: data.title,
        description: data.description || '',
        list_id: data.list_id,
        assignee_id: data.assignee_id || null,
      } });
      closeModal();
      await loadProject(state.projectData.project.id);
      renderProjectView();
      await refreshBootstrap();
      openTask(result.task.id);
      break;
    }
    case 'create-list': {
      await api(`/projects/${state.projectData.project.id}/lists`, { method: 'POST', body: { name: data.name, kind: data.kind || 'normal' } });
      closeModal();
      await loadProject(state.projectData.project.id);
      renderProjectView();
      break;
    }
    case 'update-list': {
      await api(`/lists/${form.dataset.id}`, { method: 'PATCH', body: { name: data.name } });
      closeModal();
      await loadProject(state.projectData.project.id);
      renderProjectView();
      break;
    }
    case 'update-project': {
      await api(`/projects/${state.projectData.project.id}`, { method: 'PATCH', body: { name: data.name, description: data.description } });
      closeModal();
      await loadProject(state.projectData.project.id);
      renderProjectView();
      await refreshBootstrap();
      toast('Project updated', 'success');
      break;
    }
    case 'add-member': {
      await api(`/projects/${state.projectData.project.id}/members`, { method: 'POST', body: { username: data.username } });
      await loadProject(state.projectData.project.id);
      openMembersModal();
      toast('Member added', 'success');
      break;
    }
    case 'create-workspace-agent': {
      const result = await api('/workspace/agents', { method: 'POST', body: { name: data.name, permissions: readPermissions(form) } });
      showAgentToken(result, result.agent?.name || data.name);
      break;
    }
    case 'update-workspace-agent': {
      await api(`/workspace/agents/${form.dataset.id}`, { method: 'PATCH', body: { name: data.name, permissions: readPermissions(form) } });
      await openWorkspaceAgentsModal();
      toast('Permissions saved', 'success');
      break;
    }
    case 'create-agent': {
      const result = await api(`/projects/${state.projectData.project.id}/agents`, { method: 'POST', body: { name: data.name, permissions: readPermissions(form) } });
      await loadProject(state.projectData.project.id);
      showAgentToken(result, result.agent?.name || data.name);
      break;
    }
    case 'update-agent': {
      await api(`/agents/${form.dataset.id}`, { method: 'PATCH', body: { name: data.name, permissions: readPermissions(form) } });
      await loadProject(state.projectData.project.id);
      openAgentsModal();
      toast('Permissions saved', 'success');
      break;
    }
    case 'task-comment': {
      await api(`/tasks/${form.dataset.id}/comments`, { method: 'POST', body: { body: data.body } });
      await refreshTaskModal();
      break;
    }
    case 'task-question': {
      await api(`/tasks/${form.dataset.id}/questions`, { method: 'POST', body: { body: data.body } });
      await refreshTaskModal();
      await refreshBootstrap();
      toast('Question added', 'success');
      break;
    }
    case 'task-answer': {
      await api(`/questions/${form.dataset.id}/answer`, { method: 'POST', body: { answer: data.answer } });
      await refreshTaskModal();
      await refreshBootstrap();
      toast('Answer saved', 'success');
      break;
    }
    case 'question-answer': {
      await api(`/questions/${form.dataset.id}/answer`, { method: 'POST', body: { answer: data.answer } });
      await renderQuestionsView();
      await refreshBootstrap();
      toast('Answer saved', 'success');
      break;
    }
    case 'settings-profile': {
      const result = await api('/me', { method: 'PATCH', body: { display_name: data.display_name } });
      state.user = result.user;
      toast('Profile saved', 'success');
      renderSettingsView();
      break;
    }
    case 'settings-password': {
      if (data.password !== data.confirm) { toast('Passwords do not match', 'error'); break; }
      await api('/me', { method: 'PATCH', body: { password: data.password } });
      form.reset();
      toast('Password changed', 'success');
      break;
    }
    case 'settings-notifications': {
      const body = {
        notify_task_updates: !!form.querySelector('[name="notify_task_updates"]').checked,
        notify_questions: !!form.querySelector('[name="notify_questions"]').checked,
        notify_browser: !!form.querySelector('[name="notify_browser"]').checked,
      };
      const result = await api('/notifications/settings', { method: 'PUT', body });
      state.user = result.user;
      toast('Notification settings saved', 'success');
      break;
    }
    case 'admin-create-user': {
      await api('/admin/users', { method: 'POST', body: { username: data.username, display_name: data.display_name, password: data.password, role: data.role } });
      closeModal();
      await renderAdminView(true);
      toast('User created', 'success');
      break;
    }
    case 'admin-edit-user': {
      const body = { display_name: data.display_name, role: data.role, is_active: !!form.querySelector('[name="is_active"]')?.checked };
      if (data.password) body.password = data.password;
      await api(`/admin/users/${form.dataset.id}`, { method: 'PATCH', body });
      closeModal();
      await renderAdminView(true);
      toast('User updated', 'success');
      break;
    }
    case 'admin-settings': {
      await api('/admin/settings', { method: 'PUT', body: {
        instance_name: data.instance_name,
        allow_agent_task_creation: !!form.querySelector('[name="allow_agent_task_creation"]').checked,
      } });
      state.adminData = null;
      await renderAdminView(true);
      await refreshBootstrap();
      toast('Settings saved', 'success');
      break;
    }
    case 'admin-create-agent': {
      const result = await api('/admin/agents', { method: 'POST', body: {
        project_id: data.project_id,
        owner_id: data.owner_id,
        name: data.name,
        permissions: readPermissions(form),
      } });
      state.adminData = null;
      await renderAdminView(true);
      showAgentToken(result, result.agent?.name || data.name);
      break;
    }
    default:
      break;
  }
}

/* Fix rotate flow: the preview endpoint does not exist; rotate returns the data. */
async function rotateAgent(id) {
  const agent = state.projectData?.agents.find((item) => item.id === id) || state.adminData?.agents.find((item) => item.id === id);
  const result = await api(`/agents/${id}/rotate`, { method: 'POST' });
  if (state.currentRoute.startsWith('/admin')) {
    state.adminData = null;
    await renderAdminView(true);
  } else if (state.projectData) {
    await loadProject(state.projectData.project.id);
  }
  showAgentToken(result, agent?.name || 'Agent');
}

/* ------------------------------------------------------------------ */
/* Global listeners                                                    */
/* ------------------------------------------------------------------ */

document.addEventListener('click', async (event) => {
  const target = event.target.closest('[data-action]');
  if (!target) return;
  const action = target.dataset.action;
  if (!action) return;
  event.preventDefault();
  try {
    if (action === 'rotate-agent') await rotateAgent(target.dataset.id);
    else await handleAction(action, target.dataset);
  } catch (error) {
    toast(error.message, 'error');
  }
});

document.addEventListener('submit', async (event) => {
  const form = event.target.closest('form[data-form]');
  if (!form) return;
  event.preventDefault();
  const submit = form.querySelector('[type="submit"]');
  if (submit) submit.disabled = true;
  try {
    await handleForm(form.dataset.form, form);
  } catch (error) {
    toast(error.message, 'error');
  } finally {
    if (submit) submit.disabled = false;
  }
});

document.addEventListener('change', async (event) => {
  const el = event.target;
  if (el.matches('[data-task-field]')) {
    if (!state.taskData) return;
    const task = state.taskData.task;
    const field = el.dataset.taskField;
    try {
      if (field === 'list_id') {
        await api(`/tasks/${task.id}/move`, { method: 'POST', body: { list_id: el.value } });
      } else if (field === 'due_date') {
        await api(`/tasks/${task.id}`, { method: 'PATCH', body: { due_date: el.value || null } });
      } else {
        await api(`/tasks/${task.id}`, { method: 'PATCH', body: { [field]: el.value || null } });
      }
      await refreshTaskModal();
    } catch (error) { toast(error.message, 'error'); }
  }
  if (el.matches('[name="notify_browser"]') && el.checked && 'Notification' in window) {
    try {
      const permission = await Notification.requestPermission();
      if (permission !== 'granted') {
        el.checked = false;
        toast('Browser notification permission was not granted', 'error');
      }
    } catch { el.checked = false; }
  }
});

document.addEventListener('keydown', (event) => {
  if (event.key === 'Escape' && state.overlay) {
    if (state.overlay.querySelector('.task-layout')) closeTaskModal();
    else handleAction('close-modal', {}).catch((error) => toast(error.message, 'error'));
  }
});

window.addEventListener('hashchange', () => {
  if (!state.user) { renderLogin(); return; }
  route();
});

/* ------------------------------------------------------------------ */
/* Start                                                               */
/* ------------------------------------------------------------------ */

boot();
