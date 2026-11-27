import type { HttpClient } from '../http';
import type { HealthResponse, LoginResponse, Product, User } from '../types';

export function createSystemApi(http: HttpClient) {
  return {
    health: () => http.get<HealthResponse>('/api/health'),
    login: (username: string, password: string) =>
      http.post<LoginResponse>('/api/auth/login', { username, password }),
    me: () => http.get<Pick<User, 'username' | 'role'>>('/api/auth/me'),
    products: () => http.get<Product[]>('/api/products'),
  };
}
