import { type Config, type Value } from './main';
import { type Text } from './text';

/* The lines that make the changes of a node permanent. The node never answers a secret: only the ones typed here are known */
export function toYaml(config: Config, sent: Record<string, Value>, text: Text): string {
	const lines = ['plugins:', '  sonara:'];
	let open: string[] = [];

	for (const name of config.changed) {
		const path = name.split('.'), key = path.pop();
		let depth = 0;

		while (depth < path.length && path[depth] === open[depth]) {
			depth++;
		};

		for (; depth < path.length; depth++) {
			lines.push(`${'  '.repeat(depth + 2)}${path[depth]}:`);
		};

		open = path;

		const indent = '  '.repeat(path.length + 2), value = name in config.secrets ? (config.secrets[name] ? sent[name] : '') : config.settings[name];
		lines.push(value === undefined ? `${indent}# ${key}: ${text.hiddenInYaml}` : `${indent}${key}: ${JSON.stringify(value)}`);
	};

	return `${lines.join('\n')}\n`;
};
