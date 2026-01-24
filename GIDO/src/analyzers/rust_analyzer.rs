//! # Rust Analyzer
//!
//! syn 기반 Rust 코드 분석기
//! 정확도: 1.0 (Native AST)

use std::path::Path;
use syn::{
    parse_file, Attribute, FnArg, Item, ItemEnum, ItemFn, ItemImpl, ItemMod,
    ItemStruct, ItemTrait, Pat, ReturnType, Type, Visibility as SynVisibility,
};

use super::traits::*;

/// Rust 분석기 (syn 기반)
pub struct RustAnalyzer;

impl RustAnalyzer {
    pub fn new() -> Self {
        Self
    }

    /// syn Visibility를 내부 Visibility로 변환
    fn convert_visibility(vis: &SynVisibility) -> Visibility {
        match vis {
            SynVisibility::Public(_) => Visibility::Public,
            SynVisibility::Restricted(r) => {
                // pub(crate), pub(super) 등
                let path = &r.path;
                if path.is_ident("crate") || path.is_ident("super") {
                    Visibility::Internal
                } else {
                    Visibility::Private
                }
            }
            SynVisibility::Inherited => Visibility::Private,
        }
    }

    /// doc comment 추출
    fn extract_doc_comment(attrs: &[Attribute]) -> Option<String> {
        let docs: Vec<String> = attrs
            .iter()
            .filter_map(|attr| {
                if attr.path().is_ident("doc") {
                    if let syn::Meta::NameValue(nv) = &attr.meta {
                        if let syn::Expr::Lit(lit) = &nv.value {
                            if let syn::Lit::Str(s) = &lit.lit {
                                return Some(s.value().trim().to_string());
                            }
                        }
                    }
                }
                None
            })
            .collect();

        if docs.is_empty() {
            None
        } else {
            Some(docs.join("\n"))
        }
    }

    /// 타입을 문자열로 변환
    fn type_to_string(ty: &Type) -> String {
        quote::quote!(#ty).to_string().replace(' ', "")
    }

    /// 함수 분석
    fn analyze_function(&self, func: &ItemFn) -> FunctionInfo {
        let params: Vec<ParamInfo> = func
            .sig
            .inputs
            .iter()
            .filter_map(|arg| {
                match arg {
                    FnArg::Typed(pat_type) => {
                        let name = match pat_type.pat.as_ref() {
                            Pat::Ident(ident) => ident.ident.to_string(),
                            _ => "_".to_string(),
                        };
                        Some(ParamInfo {
                            name,
                            type_annotation: Some(Self::type_to_string(&pat_type.ty)),
                            default_value: None,
                            is_optional: false,
                        })
                    }
                    FnArg::Receiver(_) => None, // self 파라미터 제외
                }
            })
            .collect();

        let return_type = match &func.sig.output {
            ReturnType::Default => None,
            ReturnType::Type(_, ty) => Some(Self::type_to_string(ty)),
        };

        // 함수 이름에서 동작 추론
        let inferred_behavior = infer_behavior_from_name(&func.sig.ident.to_string());

        FunctionInfo {
            name: func.sig.ident.to_string(),
            visibility: Self::convert_visibility(&func.vis),
            params,
            return_type,
            is_async: func.sig.asyncness.is_some(),
            doc_comment: Self::extract_doc_comment(&func.attrs),
            line_start: 0, // syn은 span 정보 제공
            line_end: 0,
            inferred_behavior,
        }
    }

    /// 구조체 분석
    fn analyze_struct(&self, item: &ItemStruct) -> StructInfo {
        let fields: Vec<FieldInfo> = match &item.fields {
            syn::Fields::Named(named) => named
                .named
                .iter()
                .map(|f| FieldInfo {
                    name: f.ident.as_ref().map(|i| i.to_string()).unwrap_or_default(),
                    type_annotation: Some(Self::type_to_string(&f.ty)),
                    visibility: Self::convert_visibility(&f.vis),
                    is_optional: false,
                    default_value: None,
                    doc_comment: Self::extract_doc_comment(&f.attrs),
                })
                .collect(),
            syn::Fields::Unnamed(unnamed) => unnamed
                .unnamed
                .iter()
                .enumerate()
                .map(|(i, f)| FieldInfo {
                    name: format!("_{}", i),
                    type_annotation: Some(Self::type_to_string(&f.ty)),
                    visibility: Self::convert_visibility(&f.vis),
                    is_optional: false,
                    default_value: None,
                    doc_comment: None,
                })
                .collect(),
            syn::Fields::Unit => Vec::new(),
        };

        StructInfo {
            name: item.ident.to_string(),
            visibility: Self::convert_visibility(&item.vis),
            fields,
            methods: Vec::new(), // impl 블록에서 채움
            doc_comment: Self::extract_doc_comment(&item.attrs),
            line_start: 0,
            line_end: 0,
            extends: None,
            implements: Vec::new(),
        }
    }

    /// 트레이트 분석
    fn analyze_trait(&self, item: &ItemTrait) -> TraitInfo {
        let methods: Vec<FunctionInfo> = item
            .items
            .iter()
            .filter_map(|trait_item| {
                if let syn::TraitItem::Fn(method) = trait_item {
                    let params: Vec<ParamInfo> = method
                        .sig
                        .inputs
                        .iter()
                        .filter_map(|arg| {
                            if let FnArg::Typed(pat_type) = arg {
                                let name = match pat_type.pat.as_ref() {
                                    Pat::Ident(ident) => ident.ident.to_string(),
                                    _ => "_".to_string(),
                                };
                                Some(ParamInfo {
                                    name,
                                    type_annotation: Some(Self::type_to_string(&pat_type.ty)),
                                    default_value: None,
                                    is_optional: false,
                                })
                            } else {
                                None
                            }
                        })
                        .collect();

                    let return_type = match &method.sig.output {
                        ReturnType::Default => None,
                        ReturnType::Type(_, ty) => Some(Self::type_to_string(ty)),
                    };

                    Some(FunctionInfo {
                        name: method.sig.ident.to_string(),
                        visibility: Visibility::Public, // trait 메서드는 기본 public
                        params,
                        return_type,
                        is_async: method.sig.asyncness.is_some(),
                        doc_comment: Self::extract_doc_comment(&method.attrs),
                        line_start: 0,
                        line_end: 0,
                        inferred_behavior: infer_behavior_from_name(&method.sig.ident.to_string()),
                    })
                } else {
                    None
                }
            })
            .collect();

        TraitInfo {
            name: item.ident.to_string(),
            visibility: Self::convert_visibility(&item.vis),
            methods,
            doc_comment: Self::extract_doc_comment(&item.attrs),
            line_start: 0,
            line_end: 0,
        }
    }

    /// Enum 분석
    fn analyze_enum(&self, item: &ItemEnum) -> EnumInfo {
        let variants: Vec<String> = item
            .variants
            .iter()
            .map(|v| v.ident.to_string())
            .collect();

        EnumInfo {
            name: item.ident.to_string(),
            visibility: Self::convert_visibility(&item.vis),
            variants,
            doc_comment: Self::extract_doc_comment(&item.attrs),
            line_start: 0,
            line_end: 0,
        }
    }

    /// impl 블록에서 메서드 추출
    fn extract_impl_methods(&self, impl_block: &ItemImpl) -> Vec<FunctionInfo> {
        impl_block
            .items
            .iter()
            .filter_map(|item| {
                if let syn::ImplItem::Fn(method) = item {
                    let params: Vec<ParamInfo> = method
                        .sig
                        .inputs
                        .iter()
                        .filter_map(|arg| {
                            if let FnArg::Typed(pat_type) = arg {
                                let name = match pat_type.pat.as_ref() {
                                    Pat::Ident(ident) => ident.ident.to_string(),
                                    _ => "_".to_string(),
                                };
                                Some(ParamInfo {
                                    name,
                                    type_annotation: Some(Self::type_to_string(&pat_type.ty)),
                                    default_value: None,
                                    is_optional: false,
                                })
                            } else {
                                None
                            }
                        })
                        .collect();

                    let return_type = match &method.sig.output {
                        ReturnType::Default => None,
                        ReturnType::Type(_, ty) => Some(Self::type_to_string(ty)),
                    };

                    Some(FunctionInfo {
                        name: method.sig.ident.to_string(),
                        visibility: Self::convert_visibility(&method.vis),
                        params,
                        return_type,
                        is_async: method.sig.asyncness.is_some(),
                        doc_comment: Self::extract_doc_comment(&method.attrs),
                        line_start: 0,
                        line_end: 0,
                        inferred_behavior: infer_behavior_from_name(&method.sig.ident.to_string()),
                    })
                } else {
                    None
                }
            })
            .collect()
    }
}

impl Default for RustAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageAnalyzer for RustAnalyzer {
    fn extensions(&self) -> &[&str] {
        &["rs"]
    }

    fn language_name(&self) -> &str {
        "Rust"
    }

    fn accuracy(&self) -> f64 {
        1.0 // Native AST - 완벽한 정확도
    }

    fn analyze_file(&self, path: &Path, content: &str) -> Result<FileAnalysis, AnalyzerError> {
        let syntax = parse_file(content)
            .map_err(|e| AnalyzerError::ParseError(e.to_string()))?;

        let mut analysis = FileAnalysis::new(
            path.to_str().unwrap_or("unknown"),
            self.language_name(),
        );

        // 라인 수 계산
        analysis.total_lines = content.lines().count();
        analysis.code_lines = content
            .lines()
            .filter(|l| {
                let trimmed = l.trim();
                !trimmed.is_empty() && !trimmed.starts_with("//")
            })
            .count();

        // 모듈 레벨 doc comment
        if !syntax.attrs.is_empty() {
            analysis.module_doc = Self::extract_doc_comment(&syntax.attrs);
        }

        // impl 블록을 구조체 이름으로 매핑
        let mut impl_methods: std::collections::HashMap<String, Vec<FunctionInfo>> =
            std::collections::HashMap::new();

        // 첫 번째 패스: impl 블록 수집
        for item in &syntax.items {
            if let Item::Impl(impl_block) = item {
                if impl_block.trait_.is_none() {
                    // 자체 impl 블록만 (trait impl 제외)
                    if let Type::Path(type_path) = impl_block.self_ty.as_ref() {
                        if let Some(segment) = type_path.path.segments.last() {
                            let type_name = segment.ident.to_string();
                            let methods = self.extract_impl_methods(impl_block);
                            impl_methods
                                .entry(type_name)
                                .or_default()
                                .extend(methods);
                        }
                    }
                }
            }
        }

        // 두 번째 패스: 아이템 분석
        for item in &syntax.items {
            match item {
                Item::Fn(func) => {
                    analysis.functions.push(self.analyze_function(func));
                }
                Item::Struct(s) => {
                    let mut struct_info = self.analyze_struct(s);
                    // impl 블록에서 메서드 추가
                    if let Some(methods) = impl_methods.remove(&struct_info.name) {
                        struct_info.methods = methods;
                    }
                    analysis.structs.push(struct_info);
                }
                Item::Trait(t) => {
                    analysis.traits.push(self.analyze_trait(t));
                }
                Item::Enum(e) => {
                    analysis.enums.push(self.analyze_enum(e));
                }
                Item::Use(u) => {
                    // use 문 분석
                    let path = quote::quote!(#u).to_string();
                    analysis.imports.push(ImportInfo {
                        path,
                        alias: None,
                        items: Vec::new(),
                    });
                }
                Item::Mod(m) => {
                    // 인라인 모듈 분석 (재귀)
                    if let ItemMod {
                        content: Some((_, items)),
                        ..
                    } = m
                    {
                        for sub_item in items {
                            match sub_item {
                                Item::Fn(func) => {
                                    let mut f = self.analyze_function(func);
                                    f.name = format!("{}::{}", m.ident, f.name);
                                    analysis.functions.push(f);
                                }
                                Item::Struct(s) => {
                                    let mut st = self.analyze_struct(s);
                                    st.name = format!("{}::{}", m.ident, st.name);
                                    analysis.structs.push(st);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        analysis.confidence = self.accuracy();
        Ok(analysis)
    }
}

/// 함수 이름에서 동작 추론
fn infer_behavior_from_name(name: &str) -> Option<String> {
    let name_lower = name.to_lowercase();

    // 일반적인 동사 패턴 매칭
    let patterns = [
        ("new", "새 인스턴스를 생성"),
        ("create", "새 리소스를 생성"),
        ("build", "객체를 구축"),
        ("init", "초기화를 수행"),
        ("get_", "값을 조회"),
        ("set_", "값을 설정"),
        ("is_", "상태를 확인"),
        ("has_", "존재 여부를 확인"),
        ("can_", "가능 여부를 확인"),
        ("should_", "필요 여부를 확인"),
        ("add", "항목을 추가"),
        ("remove", "항목을 제거"),
        ("delete", "항목을 삭제"),
        ("update", "항목을 갱신"),
        ("save", "데이터를 저장"),
        ("load", "데이터를 로드"),
        ("read", "데이터를 읽기"),
        ("write", "데이터를 쓰기"),
        ("parse", "데이터를 파싱"),
        ("validate", "유효성을 검증"),
        ("convert", "형식을 변환"),
        ("transform", "데이터를 변환"),
        ("calculate", "값을 계산"),
        ("compute", "결과를 계산"),
        ("process", "처리를 수행"),
        ("handle", "이벤트를 처리"),
        ("execute", "작업을 실행"),
        ("run", "동작을 실행"),
        ("start", "시작을 수행"),
        ("stop", "중지를 수행"),
        ("open", "연결을 열기"),
        ("close", "연결을 닫기"),
        ("connect", "연결을 수립"),
        ("disconnect", "연결을 해제"),
        ("send", "데이터를 전송"),
        ("receive", "데이터를 수신"),
        ("fetch", "원격 데이터를 가져옴"),
        ("push", "항목을 푸시"),
        ("pop", "항목을 팝"),
        ("find", "항목을 검색"),
        ("search", "검색을 수행"),
        ("filter", "필터링을 수행"),
        ("sort", "정렬을 수행"),
        ("merge", "병합을 수행"),
        ("split", "분리를 수행"),
        ("register", "등록을 수행"),
        ("unregister", "등록을 해제"),
        ("enable", "활성화를 수행"),
        ("disable", "비활성화를 수행"),
        ("serialize", "직렬화를 수행"),
        ("deserialize", "역직렬화를 수행"),
        ("encode", "인코딩을 수행"),
        ("decode", "디코딩을 수행"),
        ("encrypt", "암호화를 수행"),
        ("decrypt", "복호화를 수행"),
        ("compress", "압축을 수행"),
        ("decompress", "압축 해제를 수행"),
        ("format", "포맷팅을 수행"),
        ("render", "렌더링을 수행"),
        ("display", "표시를 수행"),
        ("print", "출력을 수행"),
        ("log", "로그를 기록"),
    ];

    for (pattern, behavior) in patterns {
        if name_lower.starts_with(pattern) || name_lower.contains(&format!("_{}", pattern)) {
            return Some(behavior.to_string());
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_analyze_simple_function() {
        let analyzer = RustAnalyzer::new();
        let code = r#"
            /// 두 숫자를 더합니다
            pub fn add(a: i32, b: i32) -> i32 {
                a + b
            }
        "#;

        let result = analyzer.analyze_file(Path::new("test.rs"), code).unwrap();
        assert_eq!(result.functions.len(), 1);
        assert_eq!(result.functions[0].name, "add");
        assert_eq!(result.functions[0].visibility, Visibility::Public);
        assert_eq!(result.functions[0].params.len(), 2);
        assert_eq!(result.functions[0].return_type, Some("i32".to_string()));
    }

    #[test]
    fn test_analyze_struct() {
        let analyzer = RustAnalyzer::new();
        let code = r#"
            /// 사용자 정보
            pub struct User {
                /// 사용자 이름
                pub name: String,
                age: u32,
            }
        "#;

        let result = analyzer.analyze_file(Path::new("test.rs"), code).unwrap();
        assert_eq!(result.structs.len(), 1);
        assert_eq!(result.structs[0].name, "User");
        assert_eq!(result.structs[0].fields.len(), 2);
        assert_eq!(result.structs[0].fields[0].name, "name");
        assert_eq!(result.structs[0].fields[0].visibility, Visibility::Public);
    }

    #[test]
    fn test_analyze_trait() {
        let analyzer = RustAnalyzer::new();
        let code = r#"
            pub trait Drawable {
                fn draw(&self);
                fn bounds(&self) -> (u32, u32);
            }
        "#;

        let result = analyzer.analyze_file(Path::new("test.rs"), code).unwrap();
        assert_eq!(result.traits.len(), 1);
        assert_eq!(result.traits[0].name, "Drawable");
        assert_eq!(result.traits[0].methods.len(), 2);
    }

    #[test]
    fn test_infer_behavior() {
        assert_eq!(infer_behavior_from_name("create_user"), Some("새 리소스를 생성".to_string()));
        assert_eq!(infer_behavior_from_name("get_name"), Some("값을 조회".to_string()));
        assert_eq!(infer_behavior_from_name("is_valid"), Some("상태를 확인".to_string()));
        assert!(infer_behavior_from_name("foo").is_none());
    }

    #[test]
    fn test_public_api_filter() {
        let analyzer = RustAnalyzer::new();
        let code = r#"
            pub fn public_fn() {}
            fn private_fn() {}
            pub struct PublicStruct {}
            struct PrivateStruct {}
        "#;

        let result = analyzer.analyze_file(Path::new("test.rs"), code).unwrap();
        let api = result.public_api();
        assert_eq!(api.functions.len(), 1);
        assert_eq!(api.structs.len(), 1);
    }
}
