// Adds a link to the same page in the other language to the menu bar.
(() => {
    const here = document.documentElement.lang === "ja" ? "ja" : "en";
    const other = here === "ja" ? "en" : "ja";
    const buttons = document.querySelector(".right-buttons");
    const at = location.pathname.lastIndexOf(`/${here}/`);
    if (!buttons || at < 0) return;
    const link = document.createElement("a");
    link.href = location.pathname.slice(0, at) + `/${other}/` + location.pathname.slice(at + 4);
    link.textContent = other === "ja" ? "日本語" : "English";
    link.lang = other;
    link.style.padding = "0 8px";
    buttons.prepend(link);
})();
