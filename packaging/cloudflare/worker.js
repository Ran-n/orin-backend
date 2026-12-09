// Forwards api.orin.breren.com to the account service's tunnel name, so the public name can be two
// levels deep and still get a free certificate (Workers custom domains). Nothing is cached or changed.
// Deployed as the Worker `orin-api-forward` with the custom domain api.orin.breren.com.
export default {
  async fetch(request) {
    const url = new URL(request.url);
    url.hostname = "orin-api.breren.com";
    return fetch(new Request(url, request));
  },
};
