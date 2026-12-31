import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";

vi.mock("@repo/app-shared/contexts/AuthContext", () => ({
  useAuth: () => ({ user: null }),
}));

vi.mock("@repo/app-shared/services/dashboardService", () => ({
  fetchRecentActivity: vi.fn().mockResolvedValue([]),
}));

import RecentActivity from "../RecentActivity";

describe("RecentActivity", () => {
  it("shows empty state when no user", async () => {
    render(
      <MemoryRouter>
        <RecentActivity />
      </MemoryRouter>
    );
    expect(await screen.findByText("No recent activity yet.")).toBeInTheDocument();
  });

  it("shows guidance text in empty state", async () => {
    render(
      <MemoryRouter>
        <RecentActivity />
      </MemoryRouter>
    );
    expect(await screen.findByText(/Start a practice test/)).toBeInTheDocument();
  });
});
