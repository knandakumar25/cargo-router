// REST API for shipment state and decision history.
import { createServer } from 'node:http';

export function createApi(repository) {
  return createServer((request, response) => {
    const send = (status, body) => {
      response.writeHead(status, body === undefined ? {} : { 'Content-Type': 'application/json' });
      response.end(body === undefined ? undefined : JSON.stringify(body));
    };
    try {
      const { pathname } = new URL(request.url, 'http://localhost');
      if (request.method !== 'GET') return send(405);
      if (pathname === '/shipment/active') return send(200, repository.monitoredShipments());

      const match = pathname.match(/^\/shipment\/([^/]+)\/(route|decisions)$/);
      if (!match) return send(404);
      const id = decodeURIComponent(match[1]);
      if (match[2] === 'decisions') return send(200, repository.decisions(id));
      const record = repository.findShipment(id);
      return record ? send(200, record) : send(404);
    } catch (error) {
      console.error(`Request failed: ${error.message}`);
      return send(400);
    }
  });
}
