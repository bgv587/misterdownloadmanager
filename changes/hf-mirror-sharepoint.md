### Fixed

- **SharePoint downloads**: the browser extension now takes a signed-in
  `download.aspx` / `DownloadDocument.aspx` / `.aspx?UniqueId=` link over as a file whatever its
  type, and the browser's session cookies of the source page's host join the download's cookie
  jar (SharePoint's FedAuth is refreshed on the page, not on the download request). A protected
  SharePoint link pasted into Add URL has no browser session: its sign-in page is reported as
  "the site sent a web page instead of the file" instead of being saved as `download.aspx`.
