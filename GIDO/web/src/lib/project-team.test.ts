import { describe, expect, it } from "vitest";
import { buildProjectTeamMembers } from "./project-team";
import type { ProjectEntry } from "@/api/projects";

function project(id: string, team: string[]): ProjectEntry {
  return {
    id,
    name: id,
    domain: "IT",
    progress: 50,
    team,
    status: "active",
  };
}

describe("buildProjectTeamMembers", () => {
  it("aggregates project team members by assignment count", () => {
    const members = buildProjectTeamMembers([
      project("alpha", [" Alice ", "Bob"]),
      project("beta", ["Alice", ""]),
    ], 0);

    expect(members).toEqual([
      {
        id: "Alice",
        name: "Alice",
        role: "프로젝트",
        status: "active",
        tasks: 2,
        unit: "건",
      },
      {
        id: "Bob",
        name: "Bob",
        role: "프로젝트",
        status: "active",
        tasks: 1,
        unit: "건",
      },
    ]);
  });

  it("falls back to aggregate active member count when project teams are empty", () => {
    expect(buildProjectTeamMembers([project("alpha", [])], 3)).toEqual([
      {
        id: "active-members",
        name: "활성 멤버",
        role: "집계",
        status: "active",
        tasks: 3,
        unit: "명",
      },
    ]);
  });

  it("returns an empty list when no team signal exists", () => {
    expect(buildProjectTeamMembers([], 0)).toEqual([]);
  });
});
