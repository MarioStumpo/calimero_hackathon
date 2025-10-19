import { AbiClient, AbiEvent } from '../../../api/AbiClient';
import { CalimeroApp } from '@calimero-network/calimero-client';

export { AbiClient };
export type { AbiEvent };

export type ApiResult<T> =
  | { data: T; error: null }
  | { data: null; error: { code: number; message: string } };

export function isOk<T>(
  result: ApiResult<T>,
): result is { data: T; error: null } {
  return result.error === null;
}

export async function createKvClient(app: CalimeroApp): Promise<AbiClient> {
  console.log('=== CREATING KV CLIENT ===');
  console.log('App:', app);
  console.log('App type:', typeof app);
  console.log('App methods:', Object.keys(app));
  
  console.log('Fetching contexts...');
  const contexts = await app.fetchContexts();
  console.log('Contexts fetched:', contexts);
  console.log('Contexts length:', contexts.length);
  
  const context = contexts[0];
  console.log('First context:', context);
  
  if (!context) {
    console.error('ERROR: No contexts available');
    throw new Error('No contexts available');
  }
  
  console.log('Creating AbiClient with app and context...');
  const client = new AbiClient(app, context);
  console.log('AbiClient created:', client);
  console.log('AbiClient methods:', Object.keys(client));
  
  return client;
}
