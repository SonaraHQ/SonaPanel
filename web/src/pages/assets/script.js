/* Shows the buttons only while a field differs from what the node answered. Without this script they always show, and the server finds what changed */
const board = document.querySelector(".board");

function isTouched(field) {
	if (field.disabled) return false;
	if (field.name.startsWith("clear:")) return field.checked;
	if (!field.name.startsWith("now:")) return false;

	const was = board.elements[field.name.replace("now:", "was:")];
	if (!was) return field.value !== "";

	const now = field.type === "checkbox" ? String(field.checked) : field.value;
	return now.trim() !== was.value.trim();
};

function update() {
	board.querySelector(".bar").hidden = !Array.from(board.elements).some(isTouched);
};

if (board) {
	board.addEventListener("input", update);
	board.addEventListener("reset", () => setTimeout(update));
	addEventListener("pageshow", update);
	update();
};

/* The metrics: the numbers under the pointer, and a new page every 30 seconds without losing the place in it */
const metrics = document.querySelector(".metrics");

function showMoment(event) {
	const lines = event.target.closest(".lines");
	document.querySelectorAll(".moment").forEach(moment => moment.parentElement !== lines && moment.remove());
	if (!lines) return;

	const box = lines.getBoundingClientRect();
	const across = (event.clientX - box.left) / box.width * 100;
	const moments = JSON.parse(lines.dataset.moments);
	const [x, main, other, when, ...values] = moments.reduce((best, moment) => Math.abs(moment[0] - across) < Math.abs(best[0] - across) ? moment : best);

	const moment = lines.querySelector(".moment") || lines.appendChild(document.createElement("div"));
	moment.className = x > 50 ? "moment left" : "moment";
	moment.style.left = x + "%";

	const tip = document.createElement("p");
	const labels = lines.closest(".chart").querySelectorAll("dt");
	tip.append(when, ...values.map((value, index) => {
		const line = document.createElement("span");
		line.append(labels[index].textContent, " ", Object.assign(document.createElement("b"), { textContent: value }));
		return line;
	}));

	moment.replaceChildren(tip, ...[main, other].map(y => {
		const dot = document.createElement("i");
		dot.style.top = y + "%";
		return dot;
	}));
};

async function renew() {
	if (document.hidden) return;

	const answer = await fetch(location.href).catch(() => null);
	if (!answer || !answer.ok) return;
	if (answer.redirected) return location.reload();

	const page = new DOMParser().parseFromString(await answer.text(), "text/html");
	for (const part of [".metrics", ".nodes"]) document.querySelector(part).replaceChildren(...page.querySelector(part).childNodes);
};

if (metrics) {
	document.addEventListener("pointermove", showMoment);
	document.addEventListener("pointerdown", showMoment);
	document.addEventListener("visibilitychange", renew);
	setInterval(renew, 30000);
};
