export interface ShippedRelease {
  tag: string;
  title: string;
  summary: string;
  url: string;
  publishedAt: string | null;
}

export interface ReleaseSnapshot {
  latestTag: string;
  rangeLabel: string;
  releases: ShippedRelease[];
}

interface GitHubReleasePayload {
  tag_name?: string;
  name?: string;
  html_url?: string;
  body?: string | null;
  published_at?: string | null;
  draft?: boolean;
  prerelease?: boolean;
}

const REPO_URL = "https://github.com/rohan-prasen/lazel";
export const GITHUB_RELEASES_API =
  "https://api.github.com/repos/rohan-prasen/lazel/releases?per_page=10";
const RELEASES_CACHE_KEY = "lazel-github-releases-v2";
const CACHE_TTL_MS = 5 * 60 * 1000;
const MAX_DISPLAY_RELEASES = 4;

const CURATED_METADATA: Record<string, { title: string; summary: string }> = {
  "v0.1.8": {
    title: "Project graph, --affected, and inspection",
    summary:
      "Adds project depends_on with ^task expansion, [workspace].inputs, Git --affected selection, --dry=json, --graph, stderr summaries, and cached log replay.",
  },
  "v0.1.7": {
    title: "Workspace scaffolding with lazel init",
    summary:
      "Generates a starter lazel.toml from root Rust, JS/TS, Python, or Go markers with lockfile runner detection, caching hints, and overwrite protection.",
  },
  "v0.1.6": {
    title: "Parallel runs and filters",
    summary:
      "Select projects with --filter and set a worker limit with --concurrency. Lazel checks for conflicting outputs before starting.",
  },
  "v0.1.5": {
    title: "Local caching",
    summary:
      "Opt-in cache = true with SHA-256 hashing over inputs, env, and upstream keys, plus atomic restores into .lazel/cache/.",
  },
  "v0.1.4": {
    title: "Windows support and self-updates",
    summary:
      "Native Windows cmd.exe support, Bash and PowerShell SHA-256 installers across x86-64 and ARM64, and atomic lazel update / lazel upgrade commands.",
  },
  "v0.1.3": {
    title: "Cross-platform release matrix",
    summary:
      "Prebuilt release archives and SHA-256 checksums across macOS, Linux, and Windows on x86-64 and ARM64.",
  },
  "v0.1.1": {
    title: "Graph runner and workspace discovery",
    summary:
      "Workspace discovery from nested subdirectories, configuration validation, cycle detection, and sequential execution.",
  },
};

export const FALLBACK_RELEASES: ReleaseSnapshot = {
  latestTag: "v0.1.8",
  rangeLabel: "v0.1.0-v0.1.8",
  releases: [
    {
      tag: "v0.1.8",
      title: CURATED_METADATA["v0.1.8"].title,
      summary: CURATED_METADATA["v0.1.8"].summary,
      url: `${REPO_URL}/releases/tag/v0.1.8`,
      publishedAt: "2026-12-19T00:00:00Z",
    },
    {
      tag: "v0.1.7",
      title: CURATED_METADATA["v0.1.7"].title,
      summary: CURATED_METADATA["v0.1.7"].summary,
      url: `${REPO_URL}/releases/tag/v0.1.7`,
      publishedAt: "2026-12-18T13:45:39Z",
    },
    {
      tag: "v0.1.6",
      title: CURATED_METADATA["v0.1.6"].title,
      summary: CURATED_METADATA["v0.1.6"].summary,
      url: `${REPO_URL}/releases/tag/v0.1.6`,
      publishedAt: "2026-11-26T12:08:08Z",
    },
    {
      tag: "v0.1.5",
      title: CURATED_METADATA["v0.1.5"].title,
      summary: CURATED_METADATA["v0.1.5"].summary,
      url: `${REPO_URL}/releases/tag/v0.1.5`,
      publishedAt: "2026-11-20T08:29:46Z",
    },
  ],
};

function sanitizeCopy(value: string): string {
  return value.replace(/[—–]/g, "-").replace(/\s+/g, " ").trim();
}

function formatDate(iso: string | null | undefined): string | null {
  if (!iso) return null;
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return null;
  return date.toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
    year: "numeric",
    timeZone: "UTC",
  });
}

function extractSummaryFromBody(
  body: string | null | undefined,
  publishedAt?: string | null,
): string {
  if (body) {
    const bullets = body
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter((line) => /^[-*]\s+/.test(line))
      .map((line) =>
        sanitizeCopy(
          line
            .replace(/^[-*]\s+/, "")
            .replace(/\s+by\s+@[\w-]+(?:\s+in\s+https?:\/\/\S+)?/gi, "")
            .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
            .replace(/`([^`]+)`/g, "$1"),
        ),
      )
      .filter((line) => line.length > 0 && !line.toLowerCase().startsWith("full changelog"));

    if (bullets.length > 0) {
      const joined = bullets.slice(0, 2).join(". ");
      return joined.endsWith(".") ? joined : `${joined}.`;
    }
  }

  const formatted = formatDate(publishedAt);
  return formatted
    ? `Published on ${formatted}. View the full release notes and assets on GitHub.`
    : "View the full release notes and prebuilt binary assets on GitHub.";
}

function normalizeReleases(payload: GitHubReleasePayload[]): ReleaseSnapshot | null {
  const stable = payload.filter(
    (entry): entry is Required<Pick<GitHubReleasePayload, "tag_name">> & GitHubReleasePayload =>
      Boolean(entry && !entry.draft && !entry.prerelease && entry.tag_name),
  );

  if (stable.length === 0) return null;

  const latestTag = sanitizeCopy(stable[0].tag_name);
  const releases: ShippedRelease[] = stable.slice(0, MAX_DISPLAY_RELEASES).map((entry) => {
    const tag = sanitizeCopy(entry.tag_name);
    const curated = CURATED_METADATA[tag];
    const cleanName = sanitizeCopy(entry.name || tag);
    const title = curated?.title || (cleanName === tag ? `Release ${tag}` : cleanName);
    const summary = curated?.summary || extractSummaryFromBody(entry.body, entry.published_at);

    return {
      tag,
      title,
      summary,
      url: entry.html_url || `${REPO_URL}/releases/tag/${encodeURIComponent(tag)}`,
      publishedAt: entry.published_at || null,
    };
  });

  return {
    latestTag,
    rangeLabel: `v0.1.0-${latestTag}`,
    releases,
  };
}

export async function fetchReleases(): Promise<ReleaseSnapshot> {
  try {
    const response = await fetch(GITHUB_RELEASES_API, {
      headers: {
        Accept: "application/vnd.github+json",
      },
      signal:
        typeof AbortSignal !== "undefined" && "timeout" in AbortSignal
          ? AbortSignal.timeout(4000)
          : undefined,
    });
    if (!response.ok) return FALLBACK_RELEASES;
    const json: unknown = await response.json();
    if (!Array.isArray(json)) return FALLBACK_RELEASES;
    return normalizeReleases(json as GitHubReleasePayload[]) || FALLBACK_RELEASES;
  } catch {
    return FALLBACK_RELEASES;
  }
}

export async function fetchReleasesClient(): Promise<ReleaseSnapshot | null> {
  try {
    const cachedRaw = sessionStorage.getItem(RELEASES_CACHE_KEY);
    if (cachedRaw) {
      const parsed = JSON.parse(cachedRaw) as { fetchedAt?: number; data?: ReleaseSnapshot };
      if (
        parsed.data &&
        typeof parsed.fetchedAt === "number" &&
        Date.now() - parsed.fetchedAt < CACHE_TTL_MS
      ) {
        return parsed.data;
      }
    }
  } catch {
    // Ignore storage read failures in private/restricted browsing modes.
  }

  try {
    const response = await fetch(GITHUB_RELEASES_API, {
      headers: {
        Accept: "application/vnd.github+json",
      },
    });
    if (!response.ok) return null;
    const json: unknown = await response.json();
    if (!Array.isArray(json)) return null;
    const normalized = normalizeReleases(json as GitHubReleasePayload[]);
    if (!normalized) return null;
    try {
      sessionStorage.setItem(
        RELEASES_CACHE_KEY,
        JSON.stringify({ fetchedAt: Date.now(), data: normalized }),
      );
    } catch {
      // Ignore storage write failures.
    }
    return normalized;
  } catch {
    return null;
  }
}
