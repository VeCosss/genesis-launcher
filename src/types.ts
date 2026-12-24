export interface MinecraftVersion { id: string; type: "release" | "snapshot" | "old_beta" | "old_alpha"; url: string; time: string; releaseTime: string }
export interface VersionManifest { latest: { release: string; snapshot: string }; versions: MinecraftVersion[] }

export interface DetectedInstance {
  id: string;
  sourceRoot: string;
  versionId: string;
  displayName: string;
  minecraftVersion: string;
  loader: string;
  loaderVersion?: string | null;
  modsCount: number;
  worldsCount: number;
  hasConfig: boolean;
  hasResourcepacks: boolean;
  hasShaderpacks: boolean;
  source: string;
  warnings: string[];
}
export interface ScanReport {
  rootsScanned: string[];
  instances: DetectedInstance[];
  warnings: string[];
}
export interface ImportedInstance {
  id: string;
  name: string;
  path: string;
  sourceRoot: string;
  versionId: string;
  loader: string;
  importedAt: string;
}
