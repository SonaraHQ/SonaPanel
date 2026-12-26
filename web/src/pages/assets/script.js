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
