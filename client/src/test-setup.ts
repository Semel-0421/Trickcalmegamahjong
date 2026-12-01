/** Tests never reach the network: account endpoints answer 404 (= auth off, guest) unless a test stubs fetch itself. */
const realFetch = globalThis.fetch;
globalThis.fetch = ((input: RequestInfo | URL, init?: RequestInit) => {
  const url = typeof input === "string" ? input : input instanceof URL ? input.pathname : input.url;
  if (/^(https?:\/\/[^/]+)?\/(auth\/|me(\/|$|\?))/.test(url)) return Promise.resolve(new Response(null, { status: 404 }));
  return realFetch(input, init);
}) as typeof fetch;
