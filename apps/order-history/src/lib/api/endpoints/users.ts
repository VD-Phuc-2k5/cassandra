import type { HttpClient } from '../http';
import type { CreateUserInput, UpdateUserInput, User } from '../types';

export function createUsersApi(http: HttpClient) {
  const path = (username: string) =>
    `/api/users/${encodeURIComponent(username)}`;
  return {
    list: () => http.get<User[]>('/api/users'),
    create: (input: CreateUserInput) => http.post<User>('/api/users', input),
    update: (username: string, input: UpdateUserInput) =>
      http.put<User>(path(username), input),
    remove: (username: string) => http.delete(path(username)),
  };
}
