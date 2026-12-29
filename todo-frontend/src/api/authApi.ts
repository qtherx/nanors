const AUTH_BASE = import.meta.env.VITE_AUTH_BASE ?? "http://127.0.0.1:8080/v1/auth";

export async function login(email: string, password: string): Promise<string> {
  const res = await fetch(`${AUTH_BASE}/login`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ email, password }),
  });
  if (!res.ok) {
    throw new Error((await res.text()) || "Login failed");
  }
  const data = (await res.json()) as { token: string };
  localStorage.setItem("token", data.token);
  return data.token;
}

export async function register(email: string, password: string): Promise<string> {
  const res = await fetch(`${AUTH_BASE}/register`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ email, password }),
  });
  if (!res.ok) {
    throw new Error((await res.text()) || "Registration failed");
  }
  const data = (await res.json()) as { token: string };
  localStorage.setItem("token", data.token);
  return data.token;
}

export async function logout(): Promise<void> {
  await fetch(`${AUTH_BASE}/logout`, { method: "POST" }).catch(() => {});
  localStorage.removeItem("token");
}
