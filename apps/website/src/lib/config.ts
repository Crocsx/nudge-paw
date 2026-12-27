/** The fixed values of the site. Values only, no logic. */

/** Where the site is published, for links that must be absolute. */
export const SITE_URL = "https://nudgepaw.ythlium.com";

export const REPOSITORY_URL = "https://github.com/Crocsx/nudge-paw";
export const RELEASES_URL = `${REPOSITORY_URL}/releases/latest`;
export const ISSUES_URL = `${REPOSITORY_URL}/issues`;

/** The release workflow gives the installers these names. */
export const DOWNLOADS = {
  windows: [
    { label: "Installer (.exe)", file: "nudge-paw-windows-setup.exe" },
    { label: "MSI", file: "nudge-paw-windows.msi" },
  ],
  linux: [
    { label: "AppImage", file: "nudge-paw-linux.AppImage" },
    { label: "Debian, Ubuntu (.deb)", file: "nudge-paw-linux.deb" },
    { label: "Fedora (.rpm)", file: "nudge-paw-linux.rpm" },
  ],
} as const;

/** Pixels per second. */
export const WALK_SPEED = 80;
/** The shortest and longest stroll, in pixels. */
export const STROLL = [160, 700] as const;
/** The shortest and longest rest between strolls. */
export const REST_MS = [2000, 6000] as const;
