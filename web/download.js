(() => {
  const button = document.getElementById("dl-windows");
  const version = document.getElementById("dl-ver");
  const API = "https://api.github.com/repos/jesubohr/murmur/releases/latest";

  fetch(API, { headers: { Accept: "application/vnd.github+json" } })
    .then((res) => (res.ok ? res.json() : Promise.reject(new Error("GitHub answered with " + res.status))))
    .then((release) => {
      version.textContent = release.tag_name;
      const asset = (release.assets || []).find((a) => /x64-setup\.exe$/i.test(a.name));
      if (asset) button.href = asset.browser_download_url;
    })
    .catch(() => {
      // Keep the link to the releases page. It lists every published installer.
    });
})();
