import { type TemplateResult, nothing, render, html } from 'lit-html';
import { type Service, services, sentTo, labels, lists, hints } from './fields';
import { live } from 'lit-html/directives/live.js';
import { invoke } from '@tauri-apps/api/core';
import { type Text, languages } from './text';
import logo from './assets/logo.svg';
import { toYaml } from './yaml';
import { en } from './locales/en';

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
	error: unknown;
	draft: Record<string, Value>;
	sent: Record<string, Value>;
};

let text: Text = en;
let nodes: LavalinkNode[] = [];
let sessions: Record<string, Session> = {};
let selected = '';
let notice: { text: string; failed: boolean } | null = null;
let editing: LavalinkNode | null = null;
let editError: unknown = null;
let sending = false;

function speak(code: string): void {
	text = languages[code] || en;
	document.documentElement.lang = text === en ? 'en' : code;
	notice = null;
	draw();
};

function explain(error: unknown): string {
	if (typeof error !== 'object' || !error || !('kind' in error)) {
		return String(error);
	};

	const failures: Record<string, string> = text.failures;
	return failures[String(error.kind)] || ('detail' in error ? String(error.detail) : String(error.kind));
};

async function start(): Promise<void> {
	speak(localStorage.getItem('language') || navigator.language.slice(0, 2));

	try {
		nodes = await invoke<LavalinkNode[]>('nodes');
	} catch (error) {
		notice = { text: explain(error), failed: true };
	};

	const first = nodes[0];
	selected = first ? first.id : '';
	draw();
	await Promise.all(nodes.map(node => load(node.id)));
};

async function load(id: string): Promise<void> {
	const session: Session = sessions[id] || { config: null, loading: false, error: null, draft: {}, sent: {} };
	sessions[id] = session;
	session.loading = true;
	draw();

	try {
		session.config = await invoke<Config>('read_config', { id });
	} catch (error) {
		session.config = null;
		session.error = error;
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
			failures.push(`${node.name}: ${explain(error)}`);
		};
	}));

	sending = false;
	notice = failures.length
		? { text: failures.join('\n'), failed: true }
		: { text: ids.length === 1 ? text.applied : text.appliedToAll(ids.length), failed: false };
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
		notice = { text: text.isBack, failed: false };
	} catch (error) {
		notice = { text: explain(error), failed: true };
	};
	draw();
};

async function copyYaml(session: Session): Promise<void> {
	if (!session.config) {
		return;
	};

	await navigator.clipboard.writeText(toYaml(session.config, session.sent, text));
	notice = { text: text.copied, failed: false };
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
		editError = error;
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
		editError = error;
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
	editError = null;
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
		title=${locked ? text.wasOff : title}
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
				placeholder=${session.draft[name] === '' ? text.willBeCleared : config.secrets[name] ? text.isSet : text.notSet}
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
			}}>${session.draft[name] === '' ? text.keep : text.clear}</button>` : nothing}
		</div>`;
	};

	if (typeof current === 'boolean') {
		return toggle(session, config, name, label(name));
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

function label(name: string): string {
	const read = labels[name];
	return read ? read(text) : name.slice(name.indexOf('.') + 1);
};

function field(session: Session, config: Config, name: string): TemplateResult {
	const forgotten = (sentTo[name] || []).filter(secret => config.secrets[secret] && !(secret in session.draft)), hint = hints[name];
	return html`<div class="field">
		<label for=${name}>${label(name)}</label>
		<div>
			${control(session, config, name)}
			${config.fileOnly.includes(name) ? html`<p class="note">${text.fileOnly}</p>` : hint ? html`<p class="note">${hint(text)}</p>` : nothing}
			${name in session.draft && session.draft[name] !== '' && forgotten.length
				? html`<p class="warning">${text.forgotten(forgotten.map(label).join(', '))}</p>`
				: nothing}
		</div>
	</div>`;
};

function strip(session: Session, config: Config, service: Service, isOff: boolean): TemplateResult {
	const order = Object.keys(labels),
		names = Object.keys(config.settings).concat(Object.keys(config.secrets)).filter(name => name.startsWith(`${service.id}.`))
			.sort((a, b) => (order.indexOf(a) + 1 || order.length + 1) - (order.indexOf(b) + 1 || order.length + 1)),
		edits = [service.audio, service.lyrics].concat(names).filter(name => name in session.draft).length,
		title = html`${service.title}${edits ? html`<span class="count">${text.toApply(edits)}</span>` : nothing}`;

	return html`<li class=${isOff ? 'off' : ''}>
		${names.length && !isOff
			? html`<details><summary>${title}</summary><div class="fields">${names.map(name => field(session, config, name))}</div></details>`
			: html`<p class="name">${title}</p>`}
		<div class="switches">
			<span>${service.audio ? toggle(session, config, service.audio, `${service.title}: ${text.music}`) : nothing}</span>
			<span>${service.lyrics ? toggle(session, config, service.lyrics, `${service.title}: ${text.lyrics}`) : nothing}</span>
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
				<h2>${text.sound}</h2>
				<div class="fields wide">${field(session, config, 'providers')}</div>
			</section>
		</div>
		<section class="card strips">
			<header><h2>${text.sources}</h2><span>${text.music}</span><span>${text.lyrics}</span></header>
			<ul>${on.map(service => strip(session, config, service, false))}</ul>
			${off.length ? html`<details class="rest">
				<summary>${text.sourcesOff(off.length)}</summary>
				<p class="note">${text.sourcesOffNote}</p>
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
					<button @click=${() => copyYaml(session)}>${text.copyYaml}</button>
					<button @click=${() => reset(node.id)}>${text.backToYaml}</button>` : nothing}
				<button ?disabled=${session.loading} @click=${() => load(node.id)}>${text.refresh}</button>
				<button @click=${() => openDialog(node)}>${text.editNode}</button>
			</div>
		</header>
		${config && config.changed.length ? html`<p class="changed">${text.different(config.changed.join(', '))}</p>` : nothing}
		${config ? board(session, config) : html`<section class="card empty">
			${session.loading ? html`<p>${text.reading}</p>` : html`<h2>${text.unreadable}</h2><p>${explain(session.error)}</p>`}
		</section>`}
		<footer>
		${notice ? html`<p class="notice ${notice.failed ? 'failed' : ''}" role="status">${notice.text}</p>` : nothing}
		${edits ? html`<div class="apply">
			<p>${text.changesToApply(edits)}</p>
			<button @click=${() => {
				session.draft = {};
				draw();
			}}>${text.discard}</button>
			${others.length > 1 ? html`<button ?disabled=${sending} @click=${() => apply(others.map(other => other.id), { ...draft })}>${text.applyToAll(others.length)}</button>` : nothing}
			<button class="primary" ?disabled=${sending} @click=${() => apply([node.id], { ...draft })}>${text.applyTo(node.name)}</button>
		</div>` : nothing}
		</footer>`;
};

function draw(): void {
	const node = nodes.find(node => node.id === selected), session = sessions[selected];

	render(html`
		<aside>
			<p class="brand"><img src=${logo} alt="" width="28" height="28">SonaPanel</p>
			<nav>
				<h2>${text.nodes}</h2>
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
			<div class="foot">
				<button @click=${() => openDialog({ id: '', name: '', url: '' })}>${text.addNode}</button>
				<select aria-label=${text.language} @change=${(event: Event) => {
					if (event.currentTarget instanceof HTMLSelectElement) {
						localStorage.setItem('language', event.currentTarget.value);
						speak(event.currentTarget.value);
					};
				}}>${Object.entries(languages).map(([code, { name }]) => html`<option value=${code} lang=${code} .selected=${code === document.documentElement.lang}>${name}</option>`)}</select>
			</div>
		</aside>
		<main>${node && session ? page(node, session) : html`<section class="card empty">
			<h2>${text.firstNode}</h2>
			<p>${text.firstNodeText}</p>
			${notice ? html`<p class="notice failed">${notice.text}</p>` : nothing}
			<button class="primary" @click=${() => openDialog({ id: '', name: '', url: '' })}>${text.addNode}</button>
		</section>`}</main>
		<dialog @cancel=${() => {
			editing = null;
		}}>${editing ? html`<form @submit=${saveNode}>
			<h2>${editing.id ? text.editNode : text.addNode}</h2>
			<label>${text.nodeName}<input name="name" required maxlength="40" .value=${editing.name} placeholder="Lavalink 1"></label>
			<label>${text.address}<input name="url" type="url" required pattern="https?://.+" .value=${editing.url} placeholder="http://localhost:2333"></label>
			<label>${text.nodePassword}<input name="password" type="password" ?required=${!editing.id} placeholder=${editing.id ? text.unchanged : 'lavalink.server.password'}></label>
			<label>${text.configPassword}<input name="configPassword" type="password" ?required=${!editing.id} placeholder=${editing.id ? text.unchanged : 'plugins.sonara.configPassword'}></label>
			<p class="note">${text.passwordNote}</p>
			${editError ? html`<p class="notice failed" role="alert">${explain(editError)}</p>` : nothing}
			<div class="actions">
				${editing.id ? html`<button type="button" class="danger" @click=${() => editing && removeNode(editing.id)}>${text.remove}</button>` : nothing}
				<button type="button" @click=${closeDialog}>${text.cancel}</button>
				<button class="primary">${editing.id ? text.save : text.add}</button>
			</div>
		</form>` : nothing}</dialog>`, document.body);
};

/* The menu of a web page (reload, print) has no place in an app, except to paste */
document.addEventListener('contextmenu', event => {
	if (!(event.target instanceof HTMLInputElement) && !(event.target instanceof HTMLTextAreaElement)) {
		event.preventDefault();
	};
});

start();
