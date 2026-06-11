export function newSpecRequirementsContent(title: string): string {
  return `## 요구사항

_초안: ${title}의 요구사항을 EARS + RFC 2119 형식으로 작성하세요._

## 검증 기준

- 각 요구사항은 테스트 또는 리뷰 기준을 포함한다.
`;
}
