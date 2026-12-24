import { type TemplateResult, nothing, render, html } from 'lit-html';
import { type Service, services, sentTo, labels, lists, hints } from './fields';
import { invoke } from '@tauri-apps/api/core';
import { live } from 'lit-html/directives/live.js';
import logo from './assets/logo.svg';
import { toYaml } from './yaml';

export type Value = boolean | number | string | string[] | null;

export interface Config {
	settings: Record<string, Value>;
	secrets: Record<string, boolean>;
	fileOnly: string[];
	changed: string[];
};

interface LavalinkNode {
	id: string;
	name: string;
	url: string;
};

interface Session {
	config: Config | null;
	loading: boolean;
	error: string;
	draft: Record<string, Value>;
	sent: Record<string, Value>;
};

let nodes: LavalinkNode[] = [];
let sessions: Record<string, Session> = {};
let selected = '';
let notice: { text: string; failed: boolean } | null = null;
let editing: LavalinkNode | null = null;
let editError = '';
let sending = false;

async function start(): Promise<void> {
	try {
		nodes = await invoke<LavalinkNode[]>('nodes');
	} catch (error) {
		notice = { text: `Could not read the list of nodes: ${error}`, failed: true };
	};

	const first = nodes[0];
	selected = first ? first.id : '';
	draw();
	await Promise.all(nodes.map(node => load(node.id)));
};

async function load(id: string): Promise<void> {
	const session: Session = sessions[id] || { config: null, loading: false, error: '', draft: {}, sent: {} };
	sessions[id] = session;
	session.loading = true;
	draw();

	try {
		session.config = await invoke<Config>('read_config', { id });
		session.error = '';
	} catch (error) {
		session.config = null;
		session.error = String(error);
	};

	session.loading = false;
	draw();
};

async function apply(ids: string[], changes: Record<string, Value>): Promise<void> {
	sending = true;
	notice = null;
	draw();

	const failures: string[] = [];
	await Promise.all(ids.map(async id => {
		const session = sessions[id], node = nodes.find(node => node.id === id);
		if (!session || !node) {
			return;
		};

		try {
			session.config = await invoke<Config>('change_config', { id, changes });
			Object.assign(session.sent, changes);
			for (const name of Object.keys(changes)) {
				delete session.draft[name];
			};
		} catch (error) {
			failures.push(`${node.name}: ${error}`);
		};
	}));

	sending = false;
	notice = failures.length
		? { text: failures.join('\n'), failed: true }
		: { text: `Applied to ${ids.length === 1 ? 'this node' : `${ids.length} nodes`}. The changes last until the restart.`, failed: false };
	draw();
};

async function reset(id: string): Promise<void> {
	const session = sessions[id];
	if (!session) {
		return;
	};

	try {
		session.config = await invoke<Config>('reset_config', { id });
		session.draft = {};
		session.sent = {};
		notice = { text: 'This node is back to its application.yml.', failed: false };
	} catch (error) {
		notice = { text: String(error), failed: true };
	};
	draw();
};

async function copyYaml(session: Session): Promise<void> {
	if (!session.config) {
		return;
	};

	await navigator.clipboard.writeText(toYaml(session.config, session.sent));
	notice = { text: 'Copied. Merge these lines into the application.yml of the node to keep them after a restart.', failed: false };
	draw();
};

async function saveNode(event: SubmitEvent): Promise<void> {
	event.preventDefault();
	const form = event.currentTarget;
	if (!editing || !(form instanceof HTMLFormElement)) {
		return;
	};

	const data = new FormData(form), id = editing.id || crypto.randomUUID();
	try {
		nodes = await invoke<LavalinkNode[]>('save_node', {
			node: { id, name: String(data.get('name')).trim(), url: String(data.get('url')).trim() },
			password: String(data.get('password')) || null,
			configPassword: String(data.get('configPassword')) || null,
		});
	} catch (error) {
		editError = String(error);
		draw();
		return;
	};

	closeDialog();
	selected = id;
	notice = null;
	await load(id);
};

async function removeNode(id: string): Promise<void> {
	try {
		nodes = await invoke<LavalinkNode[]>('remove_node', { id });
	} catch (error) {
		editError = String(error);
		draw();
		return;
	};

	delete sessions[id];
	const first = nodes[0];
	selected = first ? first.id : '';
	closeDialog();
};

function openDialog(node: LavalinkNode): void {
	editing = node;
	editError = '';
	draw();

	const dialog = document.querySelector('dialog');
	if (dialog) {
		dialog.showModal();
	};
};

function closeDialog(): void {
	const dialog = document.querySelector('dialog');
	if (dialog) {
		dialog.close();
	};
	editing = null;
	draw();
};

function change(session: Session, name: string, value: Value): void {
	const current = session.config ? session.config.settings[name] : undefined;
	if (JSON.stringify(value) === JSON.stringify(current) || (current === null && (value === '' || (Array.isArray(value) && !value.length)))) {
		delete session.draft[name];
	} else {
		session.draft[name] = value;
	};
	draw();
};

function toggle(session: Session, config: Config, name: string, title: string): TemplateResult {
	const locked = config.fileOnly.includes(name);
	return html`<input type="checkbox" role="switch" class=${name in session.draft ? 'edited' : ''} aria-label=${title}
		title=${locked ? 'Off when the node started: turn it on in application.yml, then restart' : title}
		?disabled=${locked} .checked=${live((name in session.draft ? session.draft[name] : config.settings[name]) === true)}
		@change=${(event: Event) => {
			if (event.currentTarget instanceof HTMLInputElement) {
				change(session, name, event.currentTarget.checked);
			};
		}}>`;
};

function control(session: Session, config: Config, name: string): TemplateResult {
	const isSecret = name in config.secrets, current = config.settings[name], value = name in session.draft ? session.draft[name] : current,
		locked = config.fileOnly.includes(name), edited = name in session.draft ? 'edited' : '';

	if (isSecret) {
		return html`<div class="secret">
			<input id=${name} type="password" class=${edited} autocomplete="off" spellcheck="false" ?disabled=${locked}
				placeholder=${session.draft[name] === '' ? 'Will be cleared' : config.secrets[name] ? 'Set, type to replace it' : 'Not set'}
				.value=${live(typeof session.draft[name] === 'string' ? session.draft[name] : '')}
				@input=${(event: Event) => {
					if (event.currentTarget instanceof HTMLInputElement) {
						if (event.currentTarget.value) {
							session.draft[name] = event.currentTarget.value;
						} else {
							delete session.draft[name];
						};
						draw();
					};
				}}>
			${config.secrets[name] && !locked ? html`<button type="button" @click=${() => {
				if (session.draft[name] === '') {
					delete session.draft[name];
				} else {
					session.draft[name] = '';
				};
				draw();
			}}>${session.draft[name] === '' ? 'Keep' : 'Clear'}</button>` : nothing}
		</div>`;
	};

	if (typeof current === 'boolean') {
		return toggle(session, config, name, labels[name] || name);
	};

	if (typeof current === 'number') {
		return html`<input id=${name} type="number" class=${edited} ?disabled=${locked}
			min=${name === 'flowerytts.silence' ? 0 : name === 'flowerytts.speed' ? 0.5 : 1} step=${name === 'flowerytts.speed' ? 0.1 : 1}
			.value=${live(String(value))} @change=${(event: Event) => {
				if (event.currentTarget instanceof HTMLInputElement) {
					if (event.currentTarget.value && event.currentTarget.checkValidity()) {
						change(session, name, event.currentTarget.valueAsNumber);
					} else {
						event.currentTarget.reportValidity();
						draw();
					};
				};
			}}>`;
	};

	if (Array.isArray(current) || lists.includes(name)) {
		const lines = Array.isArray(value) ? value : [];
		return html`<textarea id=${name} class=${edited} spellcheck="false" rows=${Math.max(2, lines.length)} ?disabled=${locked}
			.value=${live(lines.join('\n'))} @change=${(event: Event) => {
				if (event.currentTarget instanceof HTMLTextAreaElement) {
					change(session, name, event.currentTarget.value.split('\n').map(line => line.trim()).filter(line => line));
				};
			}}></textarea>`;
	};

	return html`<input id=${name} type="text" class=${edited} spellcheck="false" autocomplete="off" ?disabled=${locked}
		.value=${live(typeof value === 'string' ? value : '')} @input=${(event: Event) => {
			if (event.currentTarget instanceof HTMLInputElement) {
				change(session, name, event.currentTarget.value.trim());
			};
		}}>`;
};

function field(session: Session, config: Config, name: string): TemplateResult {
	const forgotten = (sentTo[name] || []).filter(secret => config.secrets[secret] && !(secret in session.draft));
	return html`<div class="field">
		<label for=${name}>${labels[name] || name.slice(name.indexOf('.') + 1)}</label>
		<div>
			${control(session, config, name)}
			${config.fileOnly.includes(name) ? html`<p class="note">Only in application.yml: the node runs it.</p>` : hints[name] ? html`<p class="note">${hints[name]}</p>` : nothing}
			${name in session.draft && session.draft[name] !== '' && forgotten.length
				? html`<p class="warning">The node forgets the ${forgotten.map(secret => labels[secret] || secret).join(' and ')} with a new address. Type ${forgotten.length > 1 ? 'them' : 'it'} again to keep ${forgotten.length > 1 ? 'them' : 'it'}.</p>`
				: nothing}
		</div>
	</div>`;
};

function strip(session: Session, config: Config, service: Service, isOff: boolean): TemplateResult {
	const order = Object.keys(labels),
		names = Object.keys(config.settings).concat(Object.keys(config.secrets)).filter(name => name.startsWith(`${service.id}.`))
			.sort((a, b) => (order.indexOf(a) + 1 || order.length + 1) - (order.indexOf(b) + 1 || order.length + 1)),
		edits = [service.audio, service.lyrics].concat(names).filter(name => name in session.draft).length,
		title = html`${service.title}${edits ? html`<span class="count">${edits} to apply</span>` : nothing}`;

	return html`<li class=${isOff ? 'off' : ''}>
		${names.length && !isOff
			? html`<details><summary>${title}</summary><div class="fields">${names.map(name => field(session, config, name))}</div></details>`
			: html`<p class="name">${title}</p>`}
		<div class="switches">
			<span>${service.audio ? toggle(session, config, service.audio, `${service.title} music`) : nothing}</span>
			<span>${service.lyrics ? toggle(session, config, service.lyrics, `${service.title} lyrics`) : nothing}</span>
		</div>
	</li>`;
};

function board(session: Session, config: Config): TemplateResult {
	const isOff = (service: Service) => [service.audio, service.lyrics].every(name => !name || config.fileOnly.includes(name)),
		on = services.filter(service => !isOff(service)), off = services.filter(isOff);

	return html`
		<div class="pair">
			<section class="card">
				<h2>SonaMeta</h2>
				<div class="fields">${['sonameta.url', 'sonameta.key', 'sonameta.sources'].map(name => field(session, config, name))}</div>
			</section>
			<section class="card">
				<h2>Where the sound comes from</h2>
				<div class="fields wide">${field(session, config, 'providers')}</div>
			</section>
		</div>
		<section class="card strips">
			<header><h2>Sources</h2><span>Music</span><span>Lyrics</span></header>
			<ul>${on.map(service => strip(session, config, service, false))}</ul>
			${off.length ? html`<details class="rest">
				<summary>${off.length} sources are off on this node</summary>
				<p class="note">Lavalink lists its sources when it starts. To use one of these, turn it on in application.yml and restart the node.</p>
				<ul>${off.map(service => strip(session, config, service, true))}</ul>
			</details>` : nothing}
		</section>`;
};

function page(node: LavalinkNode, session: Session): TemplateResult {
	const { config, draft } = session, edits = Object.keys(draft).length,
		others = nodes.filter(other => {
			const session = sessions[other.id];
			return session && session.config;
		});

	return html`
		<header class="title">
			<div><h1>${node.name}</h1><p>${node.url}</p></div>
			<div class="actions">
				${config && config.changed.length ? html`
					<button @click=${() => copyYaml(session)}>Copy for application.yml</button>
					<button @click=${() => reset(node.id)}>Back to application.yml</button>` : nothing}
				<button ?disabled=${session.loading} @click=${() => load(node.id)}>Refresh</button>
				<button @click=${() => openDialog(node)}>Edit node</button>
			</div>
		</header>
		${config && config.changed.length ? html`<p class="changed">${config.changed.length} ${config.changed.length === 1 ? 'setting differs' : 'settings differ'} from application.yml until the restart: ${config.changed.join(', ')}</p>` : nothing}
		${config ? board(session, config) : html`<section class="card empty">
			${session.loading ? html`<p>Reading the settings…</p>` : html`<h2>The settings cannot be read</h2><p>${session.error}</p>`}
		</section>`}
		<footer>
		${notice ? html`<p class="notice ${notice.failed ? 'failed' : ''}" role="status">${notice.text}</p>` : nothing}
		${edits ? html`<div class="apply">
			<p><strong>${edits}</strong> ${edits === 1 ? 'change' : 'changes'} to apply</p>
			<button @click=${() => {
				session.draft = {};
				draw();
			}}>Discard</button>
			${others.length > 1 ? html`<button ?disabled=${sending} @click=${() => apply(others.map(other => other.id), { ...draft })}>Apply to the ${others.length} nodes</button>` : nothing}
			<button class="primary" ?disabled=${sending} @click=${() => apply([node.id], { ...draft })}>Apply to ${node.name}</button>
		</div>` : nothing}
		</footer>`;
};

function draw(): void {
	const node = nodes.find(node => node.id === selected), session = sessions[selected];

	render(html`
		<aside>
			<p class="brand"><img src=${logo} alt="" width="28" height="28">SonaPanel</p>
			<nav>
				<h2>Nodes</h2>
				${nodes.map(node => {
					const session = sessions[node.id];
					return html`<button aria-current=${node.id === selected ? 'page' : nothing} @click=${() => {
						selected = node.id;
						notice = null;
						draw();
					}}><span class="lamp ${!session || session.loading ? '' : session.config ? 'good' : 'bad'}"></span><span>${node.name}</span>
					${session && Object.keys(session.draft).length ? html`<span class="count">${Object.keys(session.draft).length}</span>` : nothing}</button>`;
				})}
			</nav>
			<button @click=${() => openDialog({ id: '', name: '', url: '' })}>Add a node</button>
		</aside>
		<main>${node && session ? page(node, session) : html`<section class="card empty">
			<h2>Add your first node</h2>
			<p>Give its address and passwords to see its SonaraSrc settings and change them while it plays.</p>
			${notice ? html`<p class="notice failed">${notice.text}</p>` : nothing}
			<button class="primary" @click=${() => openDialog({ id: '', name: '', url: '' })}>Add a node</button>
		</section>`}</main>
		<dialog @cancel=${() => {
			editing = null;
		}}>${editing ? html`<form @submit=${saveNode}>
			<h2>${editing.id ? 'Edit node' : 'Add a node'}</h2>
			<label>Name<input name="name" required maxlength="40" .value=${editing.name} placeholder="Lavalink 1"></label>
			<label>Address<input name="url" type="url" required pattern="https?://.+" .value=${editing.url} placeholder="http://localhost:2333"></label>
			<label>Node password<input name="password" type="password" ?required=${!editing.id} placeholder=${editing.id ? 'Unchanged' : 'lavalink.server.password'}></label>
			<label>Config password<input name="configPassword" type="password" ?required=${!editing.id} placeholder=${editing.id ? 'Unchanged' : 'plugins.sonara.configPassword'}></label>
			<p class="note">Windows keeps both passwords in its credential store. Outside your own network, use an https address, or they travel in clear.</p>
			${editError ? html`<p class="notice failed" role="alert">${editError}</p>` : nothing}
			<div class="actions">
				${editing.id ? html`<button type="button" class="danger" @click=${() => editing && removeNode(editing.id)}>Remove</button>` : nothing}
				<button type="button" @click=${closeDialog}>Cancel</button>
				<button class="primary">${editing.id ? 'Save' : 'Add'}</button>
			</div>
		</form>` : nothing}</dialog>`, document.body);
};

start();
