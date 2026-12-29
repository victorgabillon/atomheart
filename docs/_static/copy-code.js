/* Optional copy aid; commands and complete examples remain selectable without JS. */
document.addEventListener("DOMContentLoaded", () => {
  if (!navigator.clipboard) return;
  document.querySelectorAll("div.highlight > pre").forEach((pre) => {
    if (!pre.closest(".highlight-bash, .highlight-python, .copyable")) return;
    if (pre.closest(".api-signature, .code-fragment")) return;
    const button = document.createElement("button");
    button.type = "button";
    button.className = "copy-code";
    button.textContent = "Copy";
    button.setAttribute("aria-label", "Copy code to clipboard");
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(pre.textContent);
        button.textContent = "Copied";
        setTimeout(() => { button.textContent = "Copy"; }, 1500);
      } catch { button.textContent = "Select to copy"; }
    });
    pre.before(button);
  });
});
