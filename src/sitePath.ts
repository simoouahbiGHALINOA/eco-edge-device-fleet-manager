export function sitePath(path: string): string {
  return `${import.meta.env.BASE_URL}${path.replace(/^\/+/, '')}`;
}

export function relativeSitePath(pathname: string): string {
  const basePath = import.meta.env.BASE_URL;
  if (pathname === basePath.slice(0, -1)) return '/';
  if (pathname.startsWith(basePath)) return `/${pathname.slice(basePath.length)}`;
  return pathname;
}
