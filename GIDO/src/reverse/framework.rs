//! # Framework Detection and Filtering
//!
//! 프레임워크 감지 및 보일러플레이트 필터링 로직

use crate::analyzers::FunctionInfo;

/// 프레임워크 타입 (50+ 지원)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FrameworkType {
    /// 일반 프로젝트
    #[default]
    Generic,

    // ===== Java =====
    /// eGovFrame (전자정부 표준프레임워크)
    EgovFrame,
    /// Spring Boot
    SpringBoot,
    /// Spring MVC
    SpringMvc,
    /// Struts
    Struts,
    /// JSF (JavaServer Faces)
    Jsf,
    /// Vaadin
    Vaadin,
    /// Play Framework (Java/Scala)
    Play,
    /// Micronaut
    Micronaut,
    /// Quarkus
    Quarkus,
    /// Dropwizard
    Dropwizard,
    /// Vert.x
    Vertx,
    /// GWT (Google Web Toolkit)
    Gwt,
    /// MyBatis
    MyBatis,

    // ===== JavaScript/TypeScript =====
    /// React
    React,
    /// Angular
    Angular,
    /// Vue.js
    Vue,
    /// Next.js
    Nextjs,
    /// Nuxt.js
    Nuxtjs,
    /// Express.js
    Express,
    /// NestJS
    Nestjs,
    /// Fastify
    Fastify,
    /// Koa
    Koa,
    /// Svelte/SvelteKit
    Svelte,
    /// Remix
    Remix,
    /// Gatsby
    Gatsby,
    /// Electron
    Electron,
    /// Tauri
    Tauri,

    // ===== Python =====
    /// Django
    Django,
    /// Flask
    Flask,
    /// FastAPI
    FastApi,
    /// Pyramid
    Pyramid,
    /// Tornado
    Tornado,

    // ===== Ruby =====
    /// Ruby on Rails
    Rails,
    /// Sinatra
    Sinatra,

    // ===== PHP =====
    /// Laravel
    Laravel,
    /// Symfony
    Symfony,
    /// CodeIgniter
    CodeIgniter,
    /// CakePHP
    CakePHP,
    /// Yii
    Yii,

    // ===== Go =====
    /// Gin
    Gin,
    /// Echo
    Echo,
    /// Fiber
    Fiber,
    /// Beego
    Beego,

    // ===== Rust =====
    /// Actix-web
    Actix,
    /// Rocket
    Rocket,
    /// Axum
    Axum,

    // ===== .NET =====
    /// ASP.NET Core
    AspNetCore,
    /// Blazor
    Blazor,

    // ===== Mobile =====
    /// React Native
    ReactNative,
    /// Flutter
    Flutter,
    /// Android Native
    Android,
    /// iOS/SwiftUI
    SwiftUI,
}

impl FrameworkType {
    /// 프레임워크 표시 이름
    pub fn display_name(&self) -> &'static str {
        match self {
            FrameworkType::Generic => "일반 프로젝트",
            // Java
            FrameworkType::EgovFrame => "eGovFrame (전자정부 표준프레임워크)",
            FrameworkType::SpringBoot => "Spring Boot",
            FrameworkType::SpringMvc => "Spring MVC",
            FrameworkType::Struts => "Apache Struts",
            FrameworkType::Jsf => "JavaServer Faces (JSF)",
            FrameworkType::Vaadin => "Vaadin",
            FrameworkType::Play => "Play Framework",
            FrameworkType::Micronaut => "Micronaut",
            FrameworkType::Quarkus => "Quarkus",
            FrameworkType::Dropwizard => "Dropwizard",
            FrameworkType::Vertx => "Vert.x",
            FrameworkType::Gwt => "Google Web Toolkit (GWT)",
            FrameworkType::MyBatis => "MyBatis",
            // JavaScript/TypeScript
            FrameworkType::React => "React",
            FrameworkType::Angular => "Angular",
            FrameworkType::Vue => "Vue.js",
            FrameworkType::Nextjs => "Next.js",
            FrameworkType::Nuxtjs => "Nuxt.js",
            FrameworkType::Express => "Express.js",
            FrameworkType::Nestjs => "NestJS",
            FrameworkType::Fastify => "Fastify",
            FrameworkType::Koa => "Koa",
            FrameworkType::Svelte => "Svelte/SvelteKit",
            FrameworkType::Remix => "Remix",
            FrameworkType::Gatsby => "Gatsby",
            FrameworkType::Electron => "Electron",
            FrameworkType::Tauri => "Tauri",
            // Python
            FrameworkType::Django => "Django",
            FrameworkType::Flask => "Flask",
            FrameworkType::FastApi => "FastAPI",
            FrameworkType::Pyramid => "Pyramid",
            FrameworkType::Tornado => "Tornado",
            // Ruby
            FrameworkType::Rails => "Ruby on Rails",
            FrameworkType::Sinatra => "Sinatra",
            // PHP
            FrameworkType::Laravel => "Laravel",
            FrameworkType::Symfony => "Symfony",
            FrameworkType::CodeIgniter => "CodeIgniter",
            FrameworkType::CakePHP => "CakePHP",
            FrameworkType::Yii => "Yii Framework",
            // Go
            FrameworkType::Gin => "Gin",
            FrameworkType::Echo => "Echo",
            FrameworkType::Fiber => "Fiber",
            FrameworkType::Beego => "Beego",
            // Rust
            FrameworkType::Actix => "Actix-web",
            FrameworkType::Rocket => "Rocket",
            FrameworkType::Axum => "Axum",
            // .NET
            FrameworkType::AspNetCore => "ASP.NET Core",
            FrameworkType::Blazor => "Blazor",
            // Mobile
            FrameworkType::ReactNative => "React Native",
            FrameworkType::Flutter => "Flutter",
            FrameworkType::Android => "Android (Native)",
            FrameworkType::SwiftUI => "SwiftUI/iOS",
        }
    }

    /// 프레임워크별 스킵해야 할 패턴 여부
    pub fn has_special_filter(&self) -> bool {
        matches!(
            self,
            FrameworkType::EgovFrame
                | FrameworkType::SpringBoot
                | FrameworkType::SpringMvc
                | FrameworkType::Django
                | FrameworkType::Rails
                | FrameworkType::Laravel
                | FrameworkType::Nestjs
                | FrameworkType::Angular
                | FrameworkType::React
                | FrameworkType::Vue
                | FrameworkType::Nextjs
                | FrameworkType::Flutter
                | FrameworkType::Android
                | FrameworkType::Electron
                | FrameworkType::Tauri
        )
    }
}

/// 프레임워크 필터 - 보일러플레이트 코드 필터링
pub struct FrameworkFilter {
    framework: FrameworkType,
}

impl FrameworkFilter {
    pub fn new(framework: FrameworkType) -> Self {
        Self { framework }
    }

    /// 프레임워크 특화 필터링 (has_special_filter() == true인 프레임워크용)
    pub fn is_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        match self.framework {
            FrameworkType::EgovFrame => self.is_egov_skippable(path, func),
            FrameworkType::SpringBoot | FrameworkType::SpringMvc => {
                self.is_spring_skippable(path, func)
            }
            FrameworkType::Django => self.is_django_skippable(path, func),
            FrameworkType::Rails => self.is_rails_skippable(path, func),
            FrameworkType::Laravel => self.is_laravel_skippable(path, func),
            FrameworkType::Nestjs => self.is_nestjs_skippable(path, func),
            FrameworkType::React | FrameworkType::Nextjs => self.is_react_skippable(path, func),
            FrameworkType::Angular => self.is_angular_skippable(path, func),
            FrameworkType::Vue | FrameworkType::Nuxtjs => self.is_vue_skippable(path, func),
            FrameworkType::Flutter => self.is_flutter_skippable(path, func),
            FrameworkType::Android => self.is_android_skippable(path, func),
            FrameworkType::Electron => self.is_electron_skippable(path, func),
            FrameworkType::Tauri => self.is_tauri_skippable(path, func),
            _ => false,
        }
    }

    /// eGovFrame 특화 필터링
    fn is_egov_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 1. 프레임워크 공통 클래스는 전부 스킵
        if path_lower.contains("egovframework/com/") || path_lower.contains("egovframework\\com\\")
        {
            return true;
        }

        // 2. VO 클래스는 전부 스킵 (데이터 컨테이너)
        if path_lower.ends_with("vo.java") || path_lower.contains("/vo/") {
            return true;
        }

        // 3. DAO/Mapper 클래스는 스킵 (SQL 래퍼)
        if path_lower.ends_with("dao.java") || path_lower.ends_with("mapper.java") {
            return true;
        }
        if path_lower.contains("/dao/") || path_lower.contains("/mapper/") {
            return true;
        }

        // 4. Service 구현체의 짧은 헬퍼 메서드 스킵
        if (path_lower.contains("serviceimpl") || path_lower.contains("service"))
            && func.params.is_empty()
            && func_name.len() < 8
        {
            return true;
        }

        // 5. Controller의 프레임워크 메서드 스킵
        if path_lower.contains("controller") {
            let skip_methods = ["initbinder", "modelattribute", "exceptionhandler"];
            if skip_methods.iter().any(|m| func_name.contains(m)) {
                return true;
            }
        }

        false
    }

    /// Spring Boot/MVC 특화 필터링
    fn is_spring_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // DTO/VO/Entity 클래스 스킵
        if path_lower.ends_with("dto.java")
            || path_lower.ends_with("vo.java")
            || path_lower.ends_with("entity.java")
        {
            return true;
        }
        if path_lower.contains("/dto/")
            || path_lower.contains("/vo/")
            || path_lower.contains("/entity/")
            || path_lower.contains("/domain/")
        {
            return true;
        }

        // Repository 인터페이스 스킵 (JPA 자동 생성)
        if path_lower.ends_with("repository.java") || path_lower.contains("/repository/") {
            return true;
        }

        // Config 클래스의 @Bean 메서드 스킵
        if path_lower.contains("config") && func_name.len() < 10 && func.params.is_empty() {
            return true;
        }

        // 프레임워크 메서드 스킵
        let skip_methods = [
            "initbinder",
            "modelattribute",
            "exceptionhandler",
            "afterpropertieset",
        ];
        if skip_methods.iter().any(|m| func_name.contains(m)) {
            return true;
        }

        false
    }

    /// Django 특화 필터링
    fn is_django_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // migrations 스킵
        if path_lower.contains("/migrations/") {
            return true;
        }

        // admin.py 스킵
        if path_lower.ends_with("admin.py") {
            return true;
        }

        // Model의 __str__, Meta 등 스킵
        if path_lower.ends_with("models.py") {
            let skip_methods = ["__str__", "__repr__", "__init__", "meta", "save", "delete"];
            if skip_methods.iter().any(|m| func_name.contains(m)) {
                return true;
            }
        }

        // forms.py의 clean_* 메서드는 유지하되 __init__ 스킵
        if path_lower.ends_with("forms.py") && func_name == "__init__" {
            return true;
        }

        false
    }

    /// Ruby on Rails 특화 필터링
    fn is_rails_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // db/migrate 스킵
        if path_lower.contains("/db/migrate/") || path_lower.contains("/db/schema") {
            return true;
        }

        // concerns 스킵
        if path_lower.contains("/concerns/") {
            return true;
        }

        // Model의 콜백/association 메서드 스킵
        if path_lower.contains("/models/") {
            let skip_methods = [
                "before_",
                "after_",
                "around_",
                "has_",
                "belongs_",
                "validates",
            ];
            if skip_methods.iter().any(|m| func_name.starts_with(m)) {
                return true;
            }
        }

        // ApplicationController 등 기본 클래스 스킵
        if path_lower.contains("application_controller")
            || path_lower.contains("application_record")
        {
            return true;
        }

        false
    }

    /// Laravel 특화 필터링
    fn is_laravel_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // migrations 스킵
        if path_lower.contains("/migrations/") {
            return true;
        }

        // Model의 relationship 메서드 스킵
        if path_lower.contains("/models/") {
            let skip_methods = ["hasmany", "belongsto", "hasone", "belongstomany", "morphto"];
            if skip_methods.iter().any(|m| func_name.contains(m)) {
                return true;
            }
        }

        // Middleware 스킵
        if path_lower.contains("/middleware/") {
            return true;
        }

        // Providers 스킵
        if path_lower.contains("/providers/") {
            return true;
        }

        // Request 클래스의 rules, authorize 스킵
        if path_lower.contains("/requests/") {
            let skip_methods = ["rules", "authorize", "messages"];
            if skip_methods.iter().any(|m| func_name == *m) {
                return true;
            }
        }

        false
    }

    /// NestJS 특화 필터링
    fn is_nestjs_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // DTO 클래스 스킵
        if path_lower.contains(".dto.") || path_lower.contains("/dto/") {
            return true;
        }

        // Entity 클래스 스킵
        if path_lower.contains(".entity.") || path_lower.contains("/entities/") {
            return true;
        }

        // Module 클래스 스킵
        if path_lower.ends_with(".module.ts") {
            return true;
        }

        // Guard, Interceptor, Pipe 스킵
        if path_lower.contains(".guard.")
            || path_lower.contains(".interceptor.")
            || path_lower.contains(".pipe.")
        {
            return true;
        }

        // 생성자 스킵
        if func_name == "constructor" {
            return true;
        }

        false
    }

    /// React/Next.js 특화 필터링
    fn is_react_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 스타일 파일 스킵
        if path_lower.contains(".styles.") || path_lower.contains(".styled.") {
            return true;
        }

        // 테스트 파일 스킵
        if path_lower.contains(".test.")
            || path_lower.contains(".spec.")
            || path_lower.contains("__tests__")
        {
            return true;
        }

        // 라이프사이클 훅 스킵 (비즈니스 로직 아님)
        let skip_hooks = ["useeffect", "usememo", "usecallback", "useref", "usestate"];
        if skip_hooks.iter().any(|h| func_name.starts_with(h)) {
            return true;
        }

        // 이벤트 핸들러 중 단순 래퍼 스킵
        if func_name.starts_with("handle") && func.params.len() <= 1 {
            return true;
        }

        false
    }

    /// Angular 특화 필터링
    fn is_angular_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 모듈 파일 스킵
        if path_lower.ends_with(".module.ts") {
            return true;
        }

        // spec 파일 스킵
        if path_lower.contains(".spec.ts") {
            return true;
        }

        // 라이프사이클 훅 스킵
        let lifecycle = ["ngoninit", "ngondestroy", "ngonchanges", "ngafterviewinit"];
        if lifecycle.iter().any(|l| func_name == *l) {
            return true;
        }

        // constructor 스킵
        if func_name == "constructor" {
            return true;
        }

        false
    }

    /// Vue.js/Nuxt.js 특화 필터링
    fn is_vue_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 라이프사이클 훅 스킵
        let lifecycle = [
            "mounted",
            "created",
            "beforemount",
            "beforecreate",
            "beforeupdate",
            "updated",
            "beforedestroy",
            "destroyed",
            "setup",
            "onmounted",
            "oncreated",
        ];
        if lifecycle.iter().any(|l| func_name == *l) {
            return true;
        }

        // computed, watch 스킵
        if func_name.starts_with("computed") || func_name.starts_with("watch") {
            return true;
        }

        // 테스트 파일 스킵
        if path_lower.contains(".spec.") || path_lower.contains(".test.") {
            return true;
        }

        false
    }

    /// Flutter 특화 필터링
    fn is_flutter_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // Widget의 build 메서드 스킵 (UI 코드)
        if func_name == "build" {
            return true;
        }

        // State 라이프사이클 스킵
        let lifecycle = [
            "initstate",
            "dispose",
            "didchangedependencies",
            "didupdatewidget",
        ];
        if lifecycle.iter().any(|l| func_name == *l) {
            return true;
        }

        // generated 파일 스킵
        if path_lower.contains(".g.dart") || path_lower.contains(".freezed.dart") {
            return true;
        }

        // 테스트 스킵
        if path_lower.contains("_test.dart") || path_lower.contains("/test/") {
            return true;
        }

        false
    }

    /// Android 특화 필터링
    fn is_android_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // Activity/Fragment 라이프사이클 스킵
        let lifecycle = [
            "oncreate",
            "onstart",
            "onresume",
            "onpause",
            "onstop",
            "ondestroy",
            "onrestart",
            "onsaveinstancestate",
            "onrestoreinstancestate",
            "oncreateview",
            "onviewcreated",
            "ondestroyview",
        ];
        if lifecycle.iter().any(|l| func_name == *l) {
            return true;
        }

        // generated 파일 스킵
        if path_lower.contains("/generated/") || path_lower.contains("/build/") {
            return true;
        }

        // 테스트 스킵
        if path_lower.contains("/test/") || path_lower.contains("/androidtest/") {
            return true;
        }

        // R 클래스 스킵
        if path_lower.ends_with("/r.kt") || path_lower.ends_with("/r.java") {
            return true;
        }

        false
    }

    /// Electron 특화 필터링 - 프레임워크 보일러플레이트 제외
    fn is_electron_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 1. Electron 메인/프리로드/렌더러 프레임워크 코드 스킵
        if path_lower.contains("/main/") || path_lower.contains("/preload/") {
            // IPC 핸들러, 윈도우 관리 등 프레임워크 코드
            let framework_patterns = [
                "createwindow",
                "setupipc",
                "handleipc",
                "registeripc",
                "createbrowserwindow",
                "loadurl",
                "loadfile",
                "onclosed",
                "onready",
                "onactivate",
                "onbeforequit",
                "contextbridge",
                "exposeinmainworld",
            ];
            if framework_patterns.iter().any(|p| func_name.contains(p)) {
                return true;
            }
        }

        // 2. node_modules 스킵
        if path_lower.contains("node_modules") {
            return true;
        }

        // 3. Electron 빌드 관련 스킵
        if path_lower.contains("/dist/")
            || path_lower.contains("/out/")
            || path_lower.contains("/release/")
            || path_lower.contains("/build/")
        {
            return true;
        }

        // 4. Electron 설정 파일 스킵
        if path_lower.contains("electron-builder") || path_lower.contains("forge.config") {
            return true;
        }

        // 5. 프리로드 브릿지 메서드 스킵
        if (func_name.starts_with("ipc")
            || func_name.starts_with("invoke")
            || func_name.starts_with("send")
            || func_name.starts_with("on"))
            && path_lower.contains("preload")
        {
            return true;
        }

        // 6. Electron 라이프사이클 이벤트 핸들러 스킵
        let lifecycle = [
            "app.on",
            "app.once",
            "app.when",
            "browserwindow.on",
            "ready",
            "activate",
            "window-all-closed",
            "before-quit",
        ];
        if lifecycle.iter().any(|l| func_name.contains(l)) {
            return true;
        }

        false
    }

    /// Tauri 특화 필터링 - 프레임워크 보일러플레이트 제외
    fn is_tauri_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 1. Tauri 생성 코드 스킵 (src-tauri/)
        if path_lower.contains("src-tauri/") {
            // Tauri 명령 핸들러는 비즈니스 로직이므로 유지
            // 하지만 설정/빌드 관련은 스킵
            if path_lower.contains("build.rs") || path_lower.contains("tauri.conf") {
                return true;
            }
        }

        // 2. Tauri 자동 생성 바인딩 스킵
        if path_lower.contains("/target/") || path_lower.contains("/gen/") {
            return true;
        }

        // 3. Tauri 프레임워크 매크로/함수 스킵
        let tauri_framework = [
            "tauri::builder",
            "tauri::generate_handler",
            "tauri::generate_context",
            "invoke_handler",
            "setup",
            "run",
        ];
        if tauri_framework.iter().any(|t| func_name.contains(t)) {
            return true;
        }

        // 4. Tauri 플러그인 보일러플레이트 스킵
        if path_lower.contains("/plugins/") && func_name.contains("register") {
            return true;
        }

        // 5. Tauri 윈도우/이벤트 관리 스킵
        let window_events = [
            "create_window",
            "get_window",
            "emit",
            "listen",
            "once",
            "on_window_event",
            "on_menu_event",
        ];
        if window_events.iter().any(|w| func_name.contains(w)) {
            return true;
        }

        false
    }
}

/// 유틸리티 클래스 경로 판별
pub fn is_utility_class(path: &str) -> bool {
    let path_lower = path.to_lowercase();

    // 유틸리티 패키지/디렉토리 패턴
    let util_patterns = [
        "/util/",
        "/utils/",
        "/utility/",
        "/common/",
        "/commons/",
        "/cmm/",
        "/helper/",
        "/helpers/",
        "/support/",
        "/base/",
    ];

    for pattern in &util_patterns {
        if path_lower.contains(pattern) {
            return true;
        }
    }

    // 유틸리티 클래스 이름 패턴
    let util_class_suffixes = [
        "util.java",
        "utils.java",
        "utility.java",
        "helper.java",
        "helpers.java",
        "converter.java",
        "formatter.java",
        "validator.java",
        "checker.java",
    ];

    for suffix in &util_class_suffixes {
        if path_lower.ends_with(suffix) {
            return true;
        }
    }

    false
}

/// 보일러플레이트 메서드 필터링 (Getter/Setter/생성자/유틸 등)
pub fn is_boilerplate(func: &FunctionInfo) -> bool {
    let name = func.name.to_lowercase();

    // 1. Getter/Setter 패턴 (파라미터 조건 완화)
    if name.starts_with("get") && func.params.len() <= 1 {
        return true;
    }
    if name.starts_with("set") && func.params.len() <= 2 {
        return true;
    }
    if name.starts_with("is") && func.params.is_empty() {
        return true;
    }
    if name.starts_with("has") && func.params.len() <= 1 {
        return true;
    }

    // 2. 생성자 패턴
    // Java 생성자는 대문자로 시작하고 반환타입이 없거나 `{`로 시작
    if func
        .name
        .chars()
        .next()
        .map(|c| c.is_uppercase())
        .unwrap_or(false)
    {
        if func.return_type.is_none() {
            return true;
        }
        if let Some(ret) = &func.return_type {
            if ret.starts_with("{") || ret == "void" {
                return true;
            }
        }
    }

    // 3. Object 기본 메서드
    let common_methods = [
        "tostring",
        "hashcode",
        "equals",
        "compareto",
        "clone",
        "finalize",
        "notify",
        "notifyall",
        "wait",
        "getclass",
    ];
    if common_methods.contains(&name.as_str()) {
        return true;
    }

    // 4. 프레임워크 라이프사이클 메서드
    let lifecycle_methods = [
        "init",
        "destroy",
        "release",
        "close",
        "dispose",
        "dostarttag",
        "doendtag",
        "doafterbody",
        "dofilter",
        "service",
        "setup",
        "teardown",
        "cleanup",
        "onstart",
        "onstop",
        "oncreate",
        "ondestroy",
    ];
    if lifecycle_methods.contains(&name.as_str()) {
        return true;
    }

    // 5. 유틸/변환 메서드
    let util_patterns = [
        "valueof",
        "fromstring",
        "parse",
        "format",
        "builder",
        "newinstance",
        "getinstance",
        "initvariables",
        "reset",
        "clear",
    ];
    if util_patterns.contains(&name.as_str()) {
        return true;
    }

    // 6. 너무 짧은 이름 (2글자 이하)
    if func.name.len() <= 2 {
        return true;
    }

    // 7. 숫자로 끝나는 유틸 메서드 (out2, format2 등)
    if (name.ends_with("2") || name.ends_with("3")) && name.len() <= 6 {
        return true;
    }

    // 8. 유틸리티 패턴 (날짜/문자열/숫자 변환 등)
    let util_prefixes = [
        "add",
        "format",
        "convert",
        "valid",
        "check",
        "encode",
        "decode",
        "cut",
        "pad",
        "trim",
        "remove",
        "replace",
        "split",
        "join",
        "to",
        "from",
        "parse",
        "stringify",
    ];
    for prefix in &util_prefixes {
        if name.starts_with(prefix) && !func.params.is_empty() {
            // 단순 변환/유틸 함수로 간주
            return true;
        }
    }

    // 9. 출력/로깅 메서드
    let output_methods = [
        "out", "log", "print", "debug", "info", "warn", "error", "trace", "todo", "occur",
    ];
    if output_methods.contains(&name.as_str()) {
        return true;
    }

    false
}

/// 프레임워크 감지 패턴 정의
pub fn get_framework_patterns() -> Vec<(FrameworkType, Vec<&'static str>, Vec<&'static str>)> {
    vec![
        // (프레임워크, import 패턴, 파일 경로 패턴)

        // ===== Java =====
        (
            FrameworkType::EgovFrame,
            vec!["egovframework"],
            vec!["egovframework", "egov"],
        ),
        (
            FrameworkType::SpringBoot,
            vec!["org.springframework.boot", "springboot"],
            vec!["springboot"],
        ),
        (
            FrameworkType::SpringMvc,
            vec!["org.springframework.web", "org.springframework.mvc"],
            vec!["springframework"],
        ),
        (
            FrameworkType::Struts,
            vec!["org.apache.struts", "struts2"],
            vec!["struts"],
        ),
        (
            FrameworkType::Jsf,
            vec!["javax.faces", "jakarta.faces"],
            vec!["jsf", "faces"],
        ),
        (FrameworkType::Vaadin, vec!["com.vaadin"], vec!["vaadin"]),
        (
            FrameworkType::Play,
            vec!["play.api", "play.mvc"],
            vec!["play"],
        ),
        (
            FrameworkType::Micronaut,
            vec!["io.micronaut"],
            vec!["micronaut"],
        ),
        (FrameworkType::Quarkus, vec!["io.quarkus"], vec!["quarkus"]),
        (
            FrameworkType::Dropwizard,
            vec!["io.dropwizard"],
            vec!["dropwizard"],
        ),
        (FrameworkType::Vertx, vec!["io.vertx"], vec!["vertx"]),
        (FrameworkType::Gwt, vec!["com.google.gwt"], vec!["gwt"]),
        (
            FrameworkType::MyBatis,
            vec!["org.mybatis", "org.apache.ibatis"],
            vec!["mybatis", "mapper"],
        ),
        // ===== JavaScript/TypeScript =====
        (
            FrameworkType::React,
            vec!["react", "from 'react'", "from \"react\""],
            vec!["react", ".jsx", ".tsx"],
        ),
        (
            FrameworkType::Angular,
            vec!["@angular/core", "@angular/common"],
            vec!["angular", ".component.ts"],
        ),
        (
            FrameworkType::Vue,
            vec!["vue", "from 'vue'", "@vue/"],
            vec!["vue", ".vue"],
        ),
        (
            FrameworkType::Nextjs,
            vec!["next/", "from 'next'"],
            vec!["next.config", "pages/", "app/"],
        ),
        (
            FrameworkType::Nuxtjs,
            vec!["nuxt", "@nuxt/"],
            vec!["nuxt.config"],
        ),
        (
            FrameworkType::Express,
            vec!["express", "from 'express'"],
            vec!["express"],
        ),
        (
            FrameworkType::Nestjs,
            vec!["@nestjs/core", "@nestjs/common"],
            vec!["nestjs", ".module.ts", ".controller.ts"],
        ),
        (
            FrameworkType::Fastify,
            vec!["fastify", "from 'fastify'"],
            vec!["fastify"],
        ),
        (FrameworkType::Koa, vec!["koa", "from 'koa'"], vec!["koa"]),
        (
            FrameworkType::Svelte,
            vec!["svelte", "from 'svelte'"],
            vec!["svelte", ".svelte"],
        ),
        (FrameworkType::Remix, vec!["@remix-run/"], vec!["remix"]),
        (
            FrameworkType::Gatsby,
            vec!["gatsby", "from 'gatsby'"],
            vec!["gatsby"],
        ),
        (
            FrameworkType::Electron,
            vec!["electron", "from 'electron'"],
            vec!["electron", "main.js", "preload.js"],
        ),
        (
            FrameworkType::Tauri,
            vec!["tauri", "@tauri-apps/api", "tauri::"],
            vec!["tauri", "src-tauri", "tauri.conf"],
        ),
        // ===== Python =====
        (
            FrameworkType::Django,
            vec!["django", "from django"],
            vec!["django", "settings.py", "urls.py", "views.py"],
        ),
        (
            FrameworkType::Flask,
            vec!["flask", "from flask"],
            vec!["flask"],
        ),
        (
            FrameworkType::FastApi,
            vec!["fastapi", "from fastapi"],
            vec!["fastapi"],
        ),
        (
            FrameworkType::Pyramid,
            vec!["pyramid", "from pyramid"],
            vec!["pyramid"],
        ),
        (
            FrameworkType::Tornado,
            vec!["tornado", "from tornado"],
            vec!["tornado"],
        ),
        // ===== Ruby =====
        (
            FrameworkType::Rails,
            vec!["rails", "actionpack", "activerecord"],
            vec!["rails", "app/controllers", "app/models"],
        ),
        (
            FrameworkType::Sinatra,
            vec!["sinatra", "require 'sinatra'"],
            vec!["sinatra"],
        ),
        // ===== PHP =====
        (
            FrameworkType::Laravel,
            vec!["illuminate\\", "laravel"],
            vec!["laravel", "app/Http/Controllers"],
        ),
        (
            FrameworkType::Symfony,
            vec!["symfony\\", "use Symfony"],
            vec!["symfony", "src/Controller"],
        ),
        (
            FrameworkType::CodeIgniter,
            vec!["codeigniter", "CI_Controller"],
            vec!["codeigniter", "application/controllers"],
        ),
        (
            FrameworkType::CakePHP,
            vec!["cake\\", "cakephp"],
            vec!["cakephp", "src/Controller"],
        ),
        (FrameworkType::Yii, vec!["yii\\", "use yii"], vec!["yii"]),
        // ===== Go =====
        (
            FrameworkType::Gin,
            vec!["github.com/gin-gonic/gin"],
            vec!["gin"],
        ),
        (
            FrameworkType::Echo,
            vec!["github.com/labstack/echo"],
            vec!["echo"],
        ),
        (
            FrameworkType::Fiber,
            vec!["github.com/gofiber/fiber"],
            vec!["fiber"],
        ),
        (
            FrameworkType::Beego,
            vec!["github.com/beego/beego"],
            vec!["beego"],
        ),
        // ===== Rust =====
        (
            FrameworkType::Actix,
            vec!["actix_web", "actix-web"],
            vec!["actix"],
        ),
        (
            FrameworkType::Rocket,
            vec!["rocket::", "use rocket"],
            vec!["rocket"],
        ),
        (
            FrameworkType::Axum,
            vec!["axum::", "use axum"],
            vec!["axum"],
        ),
        // ===== .NET =====
        (
            FrameworkType::AspNetCore,
            vec!["Microsoft.AspNetCore", "using Microsoft.AspNetCore"],
            vec!["aspnetcore", "Controllers/"],
        ),
        (
            FrameworkType::Blazor,
            vec!["Microsoft.AspNetCore.Components", "@page"],
            vec!["blazor", ".razor"],
        ),
        // ===== Mobile =====
        (
            FrameworkType::ReactNative,
            vec!["react-native", "from 'react-native'"],
            vec!["react-native"],
        ),
        (
            FrameworkType::Flutter,
            vec!["package:flutter", "import 'package:flutter"],
            vec!["flutter", ".dart"],
        ),
        (
            FrameworkType::Android,
            vec!["android.", "androidx."],
            vec!["android", "MainActivity", ".kt", ".gradle"],
        ),
        (
            FrameworkType::SwiftUI,
            vec!["SwiftUI", "import SwiftUI"],
            vec!["swiftui", ".swift"],
        ),
    ]
}
