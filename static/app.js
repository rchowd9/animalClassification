document.addEventListener("click", function (event) {
  const button = event.target instanceof Element && event.target.closest("[data-print]");
  if (button) {
    window.print();
  }
});
