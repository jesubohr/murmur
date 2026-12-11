(() => {
  const button = document.getElementById("dl-windows");
  const status = document.getElementById("dl-status");
  const API = "https://api.github.com/repos/jesubohr/murmur/releases/latest";
  const label = button.textContent;
  let busy = false;

  async function findInstaller() {
    const res = await fetch(API, { headers: { Accept: "application/vnd.github+json" } });
    if (res.status === 404) return null;
    if (!res.ok) throw new Error("GitHub answered with " + res.status);
    const release = await res.json();
    const asset = release.assets.find((a) => /x64-setup\.exe$/i.test(a.name));
    return asset ? { url: asset.browser_download_url, version: release.tag_name } : null;
  }

  function fail(message) {
    status.textContent = message;
    status.classList.add("error");
    button.textContent = "Try again";
  }

  button.addEventListener("click", async (e) => {
    e.preventDefault();
    if (busy) return;
    busy = true;
    button.setAttribute("aria-disabled", "true");
    status.classList.remove("error");
    status.textContent = "Finding the latest release…";
    try {
      const installer = await findInstaller();
      if (installer) {
        status.textContent = "Starting the download of Murmur " + installer.version + ".";
        button.textContent = label;
        location.href = installer.url;
      } else {
        fail("No Windows installer is published yet. Check back soon.");
      }
    } catch {
      fail("Could not reach GitHub. Check your connection and try again.");
    } finally {
      busy = false;
      button.removeAttribute("aria-disabled");
    }
  });
})();
