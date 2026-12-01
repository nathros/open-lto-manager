function showModal(id) {
	try {
		document.getElementById(id).showModal();
	} catch (e) {
		alert(`showModal[id=${id}]: ${e}`);
	}
}

function close(id) {
	try {
		document.getElementById(id).close();
	} catch (e) {
		alert(`close[id=${id}]: ${e}`);
	}
}

function hidePopover(id) {
	try {
		document.getElementById(id).hidePopover();
	} catch (e) {
		alert(`hidePopover[id=${id}]: ${e}`);
	}
}

function copyToClipboard(str) {
	if (navigator.clipboard) {
		navigator.clipboard.writeText(str);
	} else {
		try {
			const wrapper = document.createElement("div");
			document.body.appendChild(wrapper);
			const textarea = document.createElement("textarea");
			textarea.textContent = str;
			wrapper.appendChild(textarea);
			const selection = document.getSelection();
			const range = document.createRange();
			range.selectNodeContents(textarea);
			selection.removeAllRanges();
			selection.addRange(range);
			document.execCommand("copy");
			selection.removeAllRanges();
			document.body.removeChild(wrapper);
		} catch (e) {
			alert(`Failed to copy ${e}`);
		}
	}
}

function downloadFile(url, method, contentType, body) {
	fetch(url, {
		method: method,
		headers: {
			"Content-Type": contentType,
		},
		body: body,
	})
		.then((response) => {
			if (!response.ok) {
				throw new Error(`Response status: ${response.status}`);
			}
			let cd = response.headers.get("Content-Disposition");
			if (!cd) {
				throw new Error(`Missing 'Content-Disposition' header`);
			}
			response.blob().then((blob) => {
				const link = document.createElement("a");
				link.href = window.URL.createObjectURL(blob);
				link.setAttribute("download", cd.split('"')[1]);
				document.body.appendChild(link);
				link.click();
				document.body.removeChild(link);
			});
		})
		.catch((error) => {
			alert(`Download failed with error: ${error}`);
		});
}

function showContextMenu(id, xPos, yPos) {
	// Show menu, expect element to be a <button> with with a popovertarget
	const element = document.getElementById(id);
	if (element) {
		element.style.top = `${yPos - 3}px`;
		element.style.left = `${xPos - 3}px`;
		element.click(); // Show menu
	}
}
