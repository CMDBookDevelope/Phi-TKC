import { getSetting } from './settingsStore';

export interface ManagedServerStatus {
  running: boolean;
  host: string;
  connectHost?: string;
  port: number;
  serverId?: string | null;
  authRequired?: boolean;
}

export function normalizeServerBase(raw: string): string {
  const value = raw.trim();
  // Credentials belong in the password field, never in a saved URL.
  if (!value || /[\\\s?#]/.test(value)) return '';
  try {
    const url = new URL(/^[a-z][a-z\d+.-]*:\/\//i.test(value) ? value : `http://${value}`);
    if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password) return '';
    return url.href.replace(/\/+$/, '');
  } catch {
    return '';
  }
}

export function managedServerBase(server: Pick<ManagedServerStatus, 'host' | 'connectHost' | 'port'>): string {
  let host = (server.connectHost || server.host).replace(/^\[|\]$/g, '');
  if (host === '0.0.0.0' || host === '*') host = '127.0.0.1';
  if (host === '::') host = '::1';
  return normalizeServerBase(`http://${host.includes(':') ? `[${host}]` : host}:${server.port}`);
}

type Credential = { base: string; accessToken: string };
let remoteCredential: Credential | undefined;
let managedCredential: (Credential & { serverId: string }) | undefined;

export function setRemoteCredential(base: string, accessToken = '') {
  const normalized = normalizeServerBase(base);
  remoteCredential = normalized && accessToken ? { base: normalized, accessToken } : undefined;
}

export function remoteAccessToken(base: string): string | undefined {
  return remoteCredential?.base === normalizeServerBase(base) ? remoteCredential.accessToken : undefined;
}

export function configuredRemoteBase(): string {
  const base = normalizeServerBase(getSetting('remoteRenderer') || '');
  return remoteAccessToken(base) || getSetting('remoteConnected') ? base : '';
}

export function setManagedCredential(server?: ManagedServerStatus, accessToken?: string) {
  managedCredential = server?.running && server.serverId && accessToken
    ? { base: managedServerBase(server), accessToken, serverId: server.serverId }
    : undefined;
}

export function managedAccessToken(base: string, serverId?: string | null): string | undefined {
  return managedCredential && managedCredential.serverId === serverId && managedCredential.base === base
    ? managedCredential.accessToken : undefined;
}

export function serverDownloadUrl(base: string, path: string): string | undefined {
  const normalized = normalizeServerBase(base);
  // The browser logs in using its own cookie. Don't pass an API credential or
  // open a server-supplied URL outside the known download route.
  if (!normalized || !/^\/api\/jobs\/[A-Za-z\d_-]{1,96}\/download$/.test(path) || /\s/.test(path)) return undefined;
  return `${normalized}${path}`;
}
