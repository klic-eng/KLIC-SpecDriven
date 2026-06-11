import type { ProjectEntry } from "@/api/projects";

export interface ProjectTeamMember {
  id: string;
  name: string;
  role: string;
  status: "active";
  tasks: number;
  unit: string;
}

export function buildProjectTeamMembers(
  projects: ProjectEntry[],
  activeMemberCount: number,
): ProjectTeamMember[] {
  const projectCounts = new Map<string, number>();

  for (const project of projects) {
    for (const rawMember of project.team) {
      const member = rawMember.trim();
      if (member.length === 0) {
        continue;
      }
      projectCounts.set(member, (projectCounts.get(member) ?? 0) + 1);
    }
  }

  if (projectCounts.size === 0) {
    return activeMemberCount > 0
      ? [{
          id: "active-members",
          name: "활성 멤버",
          role: "집계",
          status: "active",
          tasks: activeMemberCount,
          unit: "명",
        }]
      : [];
  }

  return Array.from(projectCounts.entries())
    .sort(([leftName, leftCount], [rightName, rightCount]) => rightCount - leftCount || leftName.localeCompare(rightName))
    .map(([name, count]) => ({
      id: name,
      name,
      role: "프로젝트",
      status: "active",
      tasks: count,
      unit: "건",
    }));
}
