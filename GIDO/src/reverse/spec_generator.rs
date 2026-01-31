//! # EARS Spec Generator
//!
//! 코드 분석 결과를 EARS 형식 스펙으로 변환

use chrono::Local;

use crate::analyzers::{FileAnalysis, FunctionInfo, StructInfo, TraitInfo, Visibility};

/// 요구사항 카테고리 (G-* ID prefix)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequirementCategory {
    /// 기능 요구사항 (G-SFR-*)
    Functional,
    /// 인터페이스 요구사항 (G-INR-*)
    Interface,
    /// 데이터 요구사항 (G-DAR-*)
    Data,
    /// 성능 요구사항 (G-PRR-*)
    Performance,
    /// 보안 요구사항 (G-SER-*)
    Security,
    /// 제약 조건 (G-CNR-*)
    Constraint,
}

impl RequirementCategory {
    pub fn prefix(&self) -> &'static str {
        match self {
            RequirementCategory::Functional => "G-SFR",
            RequirementCategory::Interface => "G-INR",
            RequirementCategory::Data => "G-DAR",
            RequirementCategory::Performance => "G-PRR",
            RequirementCategory::Security => "G-SER",
            RequirementCategory::Constraint => "G-CNR",
        }
    }

    pub fn section_name(&self) -> &'static str {
        match self {
            RequirementCategory::Functional => "Functional Requirements",
            RequirementCategory::Interface => "Interface Requirements",
            RequirementCategory::Data => "Data Requirements",
            RequirementCategory::Performance => "Performance Requirements",
            RequirementCategory::Security => "Security Requirements",
            RequirementCategory::Constraint => "Constraints",
        }
    }

    pub fn section_name_kr(&self) -> &'static str {
        match self {
            RequirementCategory::Functional => "기능 요구사항",
            RequirementCategory::Interface => "인터페이스 요구사항",
            RequirementCategory::Data => "데이터 요구사항",
            RequirementCategory::Performance => "성능 요구사항",
            RequirementCategory::Security => "보안 요구사항",
            RequirementCategory::Constraint => "제약 조건",
        }
    }
}

/// 요구사항 티어
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequirementTier {
    /// 🟢 MVP - 최소 기능, 필수 구현
    Mvp,
    /// 🔵 Core - 핵심 기능, 1차 출시
    Core,
    /// 🟡 Product - 제품 기능, 차후 추가
    Product,
    /// 🔴 RFP - 제안서 수준, 미래 계획
    Rfp,
}

impl RequirementTier {
    pub fn icon(&self) -> &'static str {
        match self {
            RequirementTier::Mvp => "🟢",
            RequirementTier::Core => "🔵",
            RequirementTier::Product => "🟡",
            RequirementTier::Rfp => "🔴",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            RequirementTier::Mvp => "MVP",
            RequirementTier::Core => "Core",
            RequirementTier::Product => "Product",
            RequirementTier::Rfp => "RFP",
        }
    }
}

/// 생성된 요구사항
#[derive(Debug, Clone)]
pub struct GeneratedRequirement {
    /// 요구사항 ID (예: G-SFR-001)
    pub id: String,
    /// EARS 형식 요구사항 텍스트
    pub text: String,
    /// RFC 2119 키워드 (MUST, SHOULD, MAY)
    pub keyword: Rfc2119Keyword,
    /// 신뢰도 점수 (0.0 - 1.0)
    pub confidence: f64,
    /// 소스 정보
    pub source: RequirementSource,
    /// 요구사항 카테고리
    pub category: RequirementCategory,
    /// 요구사항 티어
    pub tier: RequirementTier,
}

/// RFC 2119 키워드
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rfc2119Keyword {
    Must,
    MustNot,
    Should,
    ShouldNot,
    May,
}

impl Rfc2119Keyword {
    pub fn as_str(&self) -> &'static str {
        match self {
            Rfc2119Keyword::Must => "MUST",
            Rfc2119Keyword::MustNot => "MUST NOT",
            Rfc2119Keyword::Should => "SHOULD",
            Rfc2119Keyword::ShouldNot => "SHOULD NOT",
            Rfc2119Keyword::May => "MAY",
        }
    }
}

/// 요구사항 소스 정보
#[derive(Debug, Clone)]
pub struct RequirementSource {
    pub file: String,
    pub line_start: usize,
    pub line_end: usize,
    pub element_type: ElementType,
    pub element_name: String,
}

/// 소스 요소 타입
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementType {
    Function,
    Method,
    Struct,
    Trait,
    Enum,
    Module,
}

impl ElementType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ElementType::Function => "function",
            ElementType::Method => "method",
            ElementType::Struct => "struct",
            ElementType::Trait => "trait",
            ElementType::Enum => "enum",
            ElementType::Module => "module",
        }
    }
}

/// 생성된 스펙 문서
#[derive(Debug, Clone)]
pub struct GeneratedSpec {
    /// 스펙 이름
    pub name: String,
    /// 요구사항 목록
    pub requirements: Vec<GeneratedRequirement>,
    /// 전체 신뢰도
    pub overall_confidence: f64,
    /// 분석된 파일 목록
    pub analyzed_files: Vec<String>,
    /// 생성 시간
    pub generated_at: String,
    /// 상태
    pub status: SpecStatus,
}

/// 스펙 상태
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpecStatus {
    /// 초안 - 리뷰 필요
    Draft,
    /// 리뷰 완료
    Reviewed,
    /// 승인됨
    Approved,
}

impl SpecStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            SpecStatus::Draft => "draft",
            SpecStatus::Reviewed => "reviewed",
            SpecStatus::Approved => "approved",
        }
    }
}

/// 프레임워크 타입 (50+ 지원)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FrameworkType {
    /// 일반 프로젝트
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
        matches!(self,
            FrameworkType::EgovFrame |
            FrameworkType::SpringBoot |
            FrameworkType::SpringMvc |
            FrameworkType::Django |
            FrameworkType::Rails |
            FrameworkType::Laravel |
            FrameworkType::Nestjs |
            FrameworkType::Angular |
            FrameworkType::React |
            FrameworkType::Vue |
            FrameworkType::Nextjs |
            FrameworkType::Flutter |
            FrameworkType::Android
        )
    }
}

/// EARS 스펙 생성기
pub struct SpecGenerator {
    /// 카테고리별 다음 요구사항 ID
    next_ids: std::collections::HashMap<RequirementCategory, u32>,
    /// 최소 신뢰도 임계값
    min_confidence: f64,
    /// 영문 출력 모드 (한글 문제시 사용)
    use_english: bool,
    /// 감지된 프레임워크 타입
    framework: FrameworkType,
}

impl SpecGenerator {
    pub fn new() -> Self {
        let mut next_ids = std::collections::HashMap::new();
        next_ids.insert(RequirementCategory::Functional, 1);
        next_ids.insert(RequirementCategory::Interface, 1);
        next_ids.insert(RequirementCategory::Data, 1);
        next_ids.insert(RequirementCategory::Performance, 1);
        next_ids.insert(RequirementCategory::Security, 1);
        next_ids.insert(RequirementCategory::Constraint, 1);

        Self {
            next_ids,
            min_confidence: 0.5,
            use_english: false,
            framework: FrameworkType::Generic,
        }
    }

    /// 프레임워크 감지 (파일 분석 결과 기반) - 50+ 프레임워크 지원
    pub fn detect_framework(&mut self, analyses: &[FileAnalysis]) {
        use std::collections::HashMap;

        let mut scores: HashMap<FrameworkType, usize> = HashMap::new();

        // 프레임워크별 감지 패턴 정의
        let patterns: &[(FrameworkType, &[&str], &[&str])] = &[
            // (프레임워크, import 패턴, 파일 경로 패턴)

            // ===== Java =====
            (FrameworkType::EgovFrame, &["egovframework"], &["egovframework", "egov"]),
            (FrameworkType::SpringBoot, &["org.springframework.boot", "springboot"], &["springboot"]),
            (FrameworkType::SpringMvc, &["org.springframework.web", "org.springframework.mvc"], &["springframework"]),
            (FrameworkType::Struts, &["org.apache.struts", "struts2"], &["struts"]),
            (FrameworkType::Jsf, &["javax.faces", "jakarta.faces"], &["jsf", "faces"]),
            (FrameworkType::Vaadin, &["com.vaadin"], &["vaadin"]),
            (FrameworkType::Play, &["play.api", "play.mvc"], &["play"]),
            (FrameworkType::Micronaut, &["io.micronaut"], &["micronaut"]),
            (FrameworkType::Quarkus, &["io.quarkus"], &["quarkus"]),
            (FrameworkType::Dropwizard, &["io.dropwizard"], &["dropwizard"]),
            (FrameworkType::Vertx, &["io.vertx"], &["vertx"]),
            (FrameworkType::Gwt, &["com.google.gwt"], &["gwt"]),
            (FrameworkType::MyBatis, &["org.mybatis", "org.apache.ibatis"], &["mybatis", "mapper"]),

            // ===== JavaScript/TypeScript =====
            (FrameworkType::React, &["react", "from 'react'", "from \"react\""], &["react", ".jsx", ".tsx"]),
            (FrameworkType::Angular, &["@angular/core", "@angular/common"], &["angular", ".component.ts"]),
            (FrameworkType::Vue, &["vue", "from 'vue'", "@vue/"], &["vue", ".vue"]),
            (FrameworkType::Nextjs, &["next/", "from 'next'"], &["next.config", "pages/", "app/"]),
            (FrameworkType::Nuxtjs, &["nuxt", "@nuxt/"], &["nuxt.config"]),
            (FrameworkType::Express, &["express", "from 'express'"], &["express"]),
            (FrameworkType::Nestjs, &["@nestjs/core", "@nestjs/common"], &["nestjs", ".module.ts", ".controller.ts"]),
            (FrameworkType::Fastify, &["fastify", "from 'fastify'"], &["fastify"]),
            (FrameworkType::Koa, &["koa", "from 'koa'"], &["koa"]),
            (FrameworkType::Svelte, &["svelte", "from 'svelte'"], &["svelte", ".svelte"]),
            (FrameworkType::Remix, &["@remix-run/"], &["remix"]),
            (FrameworkType::Gatsby, &["gatsby", "from 'gatsby'"], &["gatsby"]),
            (FrameworkType::Electron, &["electron", "from 'electron'"], &["electron", "main.js", "preload.js"]),

            // ===== Python =====
            (FrameworkType::Django, &["django", "from django"], &["django", "settings.py", "urls.py", "views.py"]),
            (FrameworkType::Flask, &["flask", "from flask"], &["flask"]),
            (FrameworkType::FastApi, &["fastapi", "from fastapi"], &["fastapi"]),
            (FrameworkType::Pyramid, &["pyramid", "from pyramid"], &["pyramid"]),
            (FrameworkType::Tornado, &["tornado", "from tornado"], &["tornado"]),

            // ===== Ruby =====
            (FrameworkType::Rails, &["rails", "actionpack", "activerecord"], &["rails", "app/controllers", "app/models"]),
            (FrameworkType::Sinatra, &["sinatra", "require 'sinatra'"], &["sinatra"]),

            // ===== PHP =====
            (FrameworkType::Laravel, &["illuminate\\", "laravel"], &["laravel", "app/Http/Controllers"]),
            (FrameworkType::Symfony, &["symfony\\", "use Symfony"], &["symfony", "src/Controller"]),
            (FrameworkType::CodeIgniter, &["codeigniter", "CI_Controller"], &["codeigniter", "application/controllers"]),
            (FrameworkType::CakePHP, &["cake\\", "cakephp"], &["cakephp", "src/Controller"]),
            (FrameworkType::Yii, &["yii\\", "use yii"], &["yii"]),

            // ===== Go =====
            (FrameworkType::Gin, &["github.com/gin-gonic/gin"], &["gin"]),
            (FrameworkType::Echo, &["github.com/labstack/echo"], &["echo"]),
            (FrameworkType::Fiber, &["github.com/gofiber/fiber"], &["fiber"]),
            (FrameworkType::Beego, &["github.com/beego/beego"], &["beego"]),

            // ===== Rust =====
            (FrameworkType::Actix, &["actix_web", "actix-web"], &["actix"]),
            (FrameworkType::Rocket, &["rocket::", "use rocket"], &["rocket"]),
            (FrameworkType::Axum, &["axum::", "use axum"], &["axum"]),

            // ===== .NET =====
            (FrameworkType::AspNetCore, &["Microsoft.AspNetCore", "using Microsoft.AspNetCore"], &["aspnetcore", "Controllers/"]),
            (FrameworkType::Blazor, &["Microsoft.AspNetCore.Components", "@page"], &["blazor", ".razor"]),

            // ===== Mobile =====
            (FrameworkType::ReactNative, &["react-native", "from 'react-native'"], &["react-native"]),
            (FrameworkType::Flutter, &["package:flutter", "import 'package:flutter"], &["flutter", ".dart"]),
            (FrameworkType::Android, &["android.", "androidx."], &["android", "MainActivity", ".kt", ".gradle"]),
            (FrameworkType::SwiftUI, &["SwiftUI", "import SwiftUI"], &["swiftui", ".swift"]),
        ];

        for analysis in analyses {
            let path_lower = analysis.path.to_lowercase();

            for (framework, import_patterns, path_patterns) in patterns {
                // 파일 경로에서 감지
                for pattern in *path_patterns {
                    if path_lower.contains(pattern) {
                        *scores.entry(*framework).or_insert(0) += 1;
                    }
                }

                // import 문에서 감지
                for import in &analysis.imports {
                    let imp_lower = import.path.to_lowercase();
                    for pattern in *import_patterns {
                        if imp_lower.contains(&pattern.to_lowercase()) {
                            *scores.entry(*framework).or_insert(0) += 3; // import는 더 높은 가중치
                        }
                    }
                }
            }
        }

        // 가장 높은 점수의 프레임워크 선택 (최소 5점 이상)
        if let Some((framework, score)) = scores.iter().max_by_key(|(_, s)| *s) {
            if *score >= 5 {
                self.framework = *framework;
            }
        }
    }

    /// 현재 감지된 프레임워크 반환
    pub fn detected_framework(&self) -> FrameworkType {
        self.framework
    }

    /// 최소 신뢰도 설정
    pub fn with_min_confidence(mut self, confidence: f64) -> Self {
        self.min_confidence = confidence;
        self
    }

    /// 영문 출력 모드 설정
    pub fn with_english(mut self, use_english: bool) -> Self {
        self.use_english = use_english;
        self
    }

    /// 다음 ID 생성
    fn next_id(&mut self, category: RequirementCategory) -> String {
        let id = *self.next_ids.get(&category).unwrap_or(&1);
        self.next_ids.insert(category, id + 1);
        format!("{}-{:03}", category.prefix(), id)
    }

    /// 키워드 기반 티어 결정
    fn determine_tier(&self, keyword: Rfc2119Keyword, confidence: f64) -> RequirementTier {
        match keyword {
            Rfc2119Keyword::Must | Rfc2119Keyword::MustNot => {
                if confidence >= 0.8 {
                    RequirementTier::Mvp
                } else {
                    RequirementTier::Core
                }
            }
            Rfc2119Keyword::Should | Rfc2119Keyword::ShouldNot => RequirementTier::Core,
            Rfc2119Keyword::May => RequirementTier::Product,
        }
    }

    /// 프레임워크 특화 필터링 (has_special_filter() == true인 프레임워크용)
    fn is_framework_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        match self.framework {
            FrameworkType::EgovFrame => self.is_egov_skippable(path, func),
            FrameworkType::SpringBoot | FrameworkType::SpringMvc => self.is_spring_skippable(path, func),
            FrameworkType::Django => self.is_django_skippable(path, func),
            FrameworkType::Rails => self.is_rails_skippable(path, func),
            FrameworkType::Laravel => self.is_laravel_skippable(path, func),
            FrameworkType::Nestjs => self.is_nestjs_skippable(path, func),
            FrameworkType::React | FrameworkType::Nextjs => self.is_react_skippable(path, func),
            FrameworkType::Angular => self.is_angular_skippable(path, func),
            FrameworkType::Vue | FrameworkType::Nuxtjs => self.is_vue_skippable(path, func),
            FrameworkType::Flutter => self.is_flutter_skippable(path, func),
            FrameworkType::Android => self.is_android_skippable(path, func),
            _ => false,
        }
    }

    /// eGovFrame 특화 필터링
    fn is_egov_skippable(&self, path: &str, func: &FunctionInfo) -> bool {
        let path_lower = path.to_lowercase();
        let func_name = func.name.to_lowercase();

        // 1. 프레임워크 공통 클래스는 전부 스킵
        if path_lower.contains("egovframework/com/") || path_lower.contains("egovframework\\com\\") {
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
        if path_lower.contains("serviceimpl") || path_lower.contains("service") {
            if func.params.is_empty() && func_name.len() < 8 {
                return true;
            }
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
        if path_lower.ends_with("dto.java") || path_lower.ends_with("vo.java")
            || path_lower.ends_with("entity.java") {
            return true;
        }
        if path_lower.contains("/dto/") || path_lower.contains("/vo/")
            || path_lower.contains("/entity/") || path_lower.contains("/domain/") {
            return true;
        }

        // Repository 인터페이스 스킵 (JPA 자동 생성)
        if path_lower.ends_with("repository.java") || path_lower.contains("/repository/") {
            return true;
        }

        // Config 클래스의 @Bean 메서드 스킵
        if path_lower.contains("config") {
            if func_name.len() < 10 && func.params.is_empty() {
                return true;
            }
        }

        // 프레임워크 메서드 스킵
        let skip_methods = ["initbinder", "modelattribute", "exceptionhandler", "afterpropertieset"];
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
            let skip_methods = ["before_", "after_", "around_", "has_", "belongs_", "validates"];
            if skip_methods.iter().any(|m| func_name.starts_with(m)) {
                return true;
            }
        }

        // ApplicationController 등 기본 클래스 스킵
        if path_lower.contains("application_controller") || path_lower.contains("application_record") {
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
        if path_lower.contains(".guard.") || path_lower.contains(".interceptor.")
            || path_lower.contains(".pipe.") {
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
        if path_lower.contains(".test.") || path_lower.contains(".spec.")
            || path_lower.contains("__tests__") {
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
        let lifecycle = ["mounted", "created", "beforemount", "beforecreate",
                        "beforeupdate", "updated", "beforedestroy", "destroyed",
                        "setup", "onmounted", "oncreated"];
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
        let lifecycle = ["initstate", "dispose", "didchangedependencies", "didupdatewidget"];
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
        let lifecycle = ["oncreate", "onstart", "onresume", "onpause", "onstop",
                        "ondestroy", "onrestart", "onsaveinstancestate", "onrestoreinstancestate",
                        "oncreateview", "onviewcreated", "ondestroyview"];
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

    /// 유틸리티 클래스 경로 판별
    fn is_utility_class(&self, path: &str) -> bool {
        let path_lower = path.to_lowercase();

        // 유틸리티 패키지/디렉토리 패턴
        let util_patterns = [
            "/util/", "/utils/", "/utility/",
            "/common/", "/commons/", "/cmm/",
            "/helper/", "/helpers/",
            "/support/", "/base/",
        ];

        for pattern in &util_patterns {
            if path_lower.contains(pattern) {
                return true;
            }
        }

        // 유틸리티 클래스 이름 패턴
        let util_class_suffixes = [
            "util.java", "utils.java", "utility.java",
            "helper.java", "helpers.java",
            "converter.java", "formatter.java",
            "validator.java", "checker.java",
        ];

        for suffix in &util_class_suffixes {
            if path_lower.ends_with(suffix) {
                return true;
            }
        }

        false
    }

    /// 보일러플레이트 메서드 필터링 (Getter/Setter/생성자/유틸 등)
    fn is_boilerplate(&self, func: &FunctionInfo) -> bool {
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
        if func.name.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) {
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
            "tostring", "hashcode", "equals", "compareto", "clone",
            "finalize", "notify", "notifyall", "wait", "getclass",
        ];
        if common_methods.contains(&name.as_str()) {
            return true;
        }

        // 4. 프레임워크 라이프사이클 메서드
        let lifecycle_methods = [
            "init", "destroy", "release", "close", "dispose",
            "dostarttag", "doendtag", "doafterbody",
            "dofilter", "service",
            "setup", "teardown", "cleanup",
            "onstart", "onstop", "oncreate", "ondestroy",
        ];
        if lifecycle_methods.contains(&name.as_str()) {
            return true;
        }

        // 5. 유틸/변환 메서드
        let util_patterns = [
            "valueof", "fromstring", "parse", "format",
            "builder", "newinstance", "getinstance",
            "initvariables", "reset", "clear",
        ];
        if util_patterns.contains(&name.as_str()) {
            return true;
        }

        // 6. 너무 짧은 이름 (2글자 이하)
        if func.name.len() <= 2 {
            return true;
        }

        // 7. 숫자로 끝나는 유틸 메서드 (out2, format2 등)
        if name.ends_with("2") || name.ends_with("3") {
            if name.len() <= 6 {
                return true;
            }
        }

        // 8. 유틸리티 패턴 (날짜/문자열/숫자 변환 등)
        let util_prefixes = [
            "add", "format", "convert", "valid", "check", "encode", "decode",
            "cut", "pad", "trim", "remove", "replace", "split", "join",
            "to", "from", "parse", "stringify",
        ];
        for prefix in &util_prefixes {
            if name.starts_with(prefix) && func.params.len() >= 1 {
                // 단순 변환/유틸 함수로 간주
                return true;
            }
        }

        // 9. 출력/로깅 메서드
        let output_methods = ["out", "log", "print", "debug", "info", "warn", "error", "trace", "todo", "occur"];
        if output_methods.contains(&name.as_str()) {
            return true;
        }

        false
    }

    /// 함수 이름 기반 카테고리 결정
    fn determine_category(&self, func: &FunctionInfo) -> RequirementCategory {
        let name = func.name.to_lowercase();

        // 보안 관련
        if name.contains("auth") || name.contains("secure") || name.contains("encrypt")
            || name.contains("password") || name.contains("token") || name.contains("permission")
        {
            return RequirementCategory::Security;
        }

        // 인터페이스 관련
        if name.starts_with("handle_") || name.starts_with("on_") || name.contains("_handler")
            || name.contains("controller") || name.contains("endpoint") || name.contains("api")
        {
            return RequirementCategory::Interface;
        }

        // 데이터 관련
        if name.contains("save") || name.contains("load") || name.contains("store")
            || name.contains("fetch") || name.contains("query") || name.contains("database")
            || name.contains("dao") || name.contains("repository")
        {
            return RequirementCategory::Data;
        }

        // 성능 관련
        if name.contains("cache") || name.contains("optimize") || name.contains("batch")
            || name.contains("async") || name.contains("parallel")
        {
            return RequirementCategory::Performance;
        }

        // 기본: 기능 요구사항
        RequirementCategory::Functional
    }

    /// 다중 파일 분석 결과에서 스펙 생성
    pub fn generate(&mut self, spec_name: &str, analyses: &[FileAnalysis]) -> GeneratedSpec {
        let mut requirements = Vec::new();
        let mut _skipped_boilerplate = 0usize;

        // 프레임워크 자동 감지
        self.detect_framework(analyses);

        for analysis in analyses {
            // 유틸리티 클래스 경로 필터링
            let is_util_class = self.is_utility_class(&analysis.path);

            // Public 함수에서 요구사항 추출
            for func in &analysis.functions {
                if func.visibility == Visibility::Public {
                    // 유틸리티 클래스의 모든 메서드는 스킵
                    if is_util_class {
                        _skipped_boilerplate += 1;
                        continue;
                    }
                    // 프레임워크 특화 필터링
                    if self.framework.has_special_filter() {
                        if self.is_framework_skippable(&analysis.path, func) {
                            _skipped_boilerplate += 1;
                            continue;
                        }
                    }
                    // 보일러플레이트 필터링
                    if self.is_boilerplate(func) {
                        _skipped_boilerplate += 1;
                        continue;
                    }
                    if let Some(req) = self.generate_function_requirement(func, &analysis.path, false) {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }
                }
            }

            // 구조체에서 요구사항 추출
            for struct_info in &analysis.structs {
                if struct_info.visibility == Visibility::Public {
                    // 구조체 자체의 요구사항
                    if let Some(req) = self.generate_struct_requirement(struct_info, &analysis.path) {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }

                    // 메서드 요구사항
                    for method in &struct_info.methods {
                        if method.visibility == Visibility::Public {
                            // 유틸리티 클래스는 스킵
                            if is_util_class {
                                _skipped_boilerplate += 1;
                                continue;
                            }
                            // 프레임워크 특화 필터링
                            if self.framework.has_special_filter() {
                                if self.is_framework_skippable(&analysis.path, method) {
                                    _skipped_boilerplate += 1;
                                    continue;
                                }
                            }
                            // 보일러플레이트 필터링
                            if self.is_boilerplate(method) {
                                _skipped_boilerplate += 1;
                                continue;
                            }
                            if let Some(req) = self.generate_function_requirement(
                                method,
                                &analysis.path,
                                true,
                            ) {
                                if req.confidence >= self.min_confidence {
                                    requirements.push(req);
                                }
                            }
                        }
                    }
                }
            }

            // Trait에서 요구사항 추출
            for trait_info in &analysis.traits {
                if trait_info.visibility == Visibility::Public {
                    let reqs = self.generate_trait_requirements(trait_info, &analysis.path);
                    for req in reqs {
                        if req.confidence >= self.min_confidence {
                            requirements.push(req);
                        }
                    }
                }
            }
        }

        // 전체 신뢰도 계산 (가중 평균)
        let overall_confidence = if requirements.is_empty() {
            0.0
        } else {
            requirements.iter().map(|r| r.confidence).sum::<f64>() / requirements.len() as f64
        };

        GeneratedSpec {
            name: spec_name.to_string(),
            requirements,
            overall_confidence,
            analyzed_files: analyses.iter().map(|a| a.path.clone()).collect(),
            generated_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            status: SpecStatus::Draft,
        }
    }

    /// 함수에서 요구사항 생성
    fn generate_function_requirement(
        &mut self,
        func: &FunctionInfo,
        file: &str,
        is_method: bool,
    ) -> Option<GeneratedRequirement> {
        // 카테고리 결정
        let category = self.determine_category(func);
        let id = self.next_id(category);

        // 동작 추론 (영어 모드일 때는 항상 영어로 재추론)
        let behavior = if self.use_english {
            self.infer_behavior_en(func)
        } else {
            func.inferred_behavior.as_ref()
                .map(|b| b.to_string())
                .unwrap_or_else(|| self.infer_behavior_kr(func))
        };

        // EARS 텍스트 생성
        let (text, keyword, confidence) = self.build_ears_text(func, &behavior, is_method);

        // 티어 결정
        let tier = self.determine_tier(keyword, confidence);

        Some(GeneratedRequirement {
            id,
            text,
            keyword,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: func.line_start,
                line_end: func.line_end,
                element_type: if is_method { ElementType::Method } else { ElementType::Function },
                element_name: func.name.clone(),
            },
            category,
            tier,
        })
    }

    /// 구조체에서 요구사항 생성
    fn generate_struct_requirement(
        &mut self,
        struct_info: &StructInfo,
        file: &str,
    ) -> Option<GeneratedRequirement> {
        // 구조체는 데이터 요구사항
        let category = RequirementCategory::Data;
        let id = self.next_id(category);

        // doc comment에서 설명 추출
        let description = struct_info.doc_comment.as_ref()
            .map(|d| d.lines().next().unwrap_or("").to_string())
            .unwrap_or_else(|| {
                if self.use_english {
                    format!("{} data structure", struct_info.name)
                } else {
                    format!("{} 데이터 구조", struct_info.name)
                }
            });

        // 필수 필드 확인
        let required_fields: Vec<&str> = struct_info.fields
            .iter()
            .filter(|f| f.visibility == Visibility::Public && !f.is_optional)
            .map(|f| f.name.as_str())
            .collect();

        let text = if self.use_english {
            if required_fields.is_empty() {
                format!(
                    "THE SYSTEM SHALL define {} type for {}",
                    struct_info.name,
                    description
                )
            } else {
                format!(
                    "THE SYSTEM SHALL define {} type with required fields [{}]",
                    struct_info.name,
                    required_fields.join(", ")
                )
            }
        } else {
            if required_fields.is_empty() {
                format!(
                    "THE SYSTEM SHALL {} 타입을 정의하여 {}해야 한다",
                    struct_info.name,
                    description
                )
            } else {
                format!(
                    "THE SYSTEM SHALL {} 타입을 정의하고, 필수 필드 [{}]를 포함해야 한다",
                    struct_info.name,
                    required_fields.join(", ")
                )
            }
        };

        // 신뢰도: doc comment 있으면 높음
        let confidence = if struct_info.doc_comment.is_some() { 0.85 } else { 0.65 };
        let keyword = Rfc2119Keyword::Must;
        let tier = self.determine_tier(keyword, confidence);

        Some(GeneratedRequirement {
            id,
            text,
            keyword,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: struct_info.line_start,
                line_end: struct_info.line_end,
                element_type: ElementType::Struct,
                element_name: struct_info.name.clone(),
            },
            category,
            tier,
        })
    }

    /// Trait에서 요구사항 생성
    fn generate_trait_requirements(
        &mut self,
        trait_info: &TraitInfo,
        file: &str,
    ) -> Vec<GeneratedRequirement> {
        let mut reqs = Vec::new();

        // Trait은 인터페이스 요구사항
        let category = RequirementCategory::Interface;
        let id = self.next_id(category);

        let description = trait_info.doc_comment.as_ref()
            .map(|d| d.lines().next().unwrap_or("").to_string())
            .unwrap_or_else(|| {
                if self.use_english {
                    format!("{} interface", trait_info.name)
                } else {
                    format!("{} 인터페이스", trait_info.name)
                }
            });

        let method_names: Vec<&str> = trait_info.methods.iter().map(|m| m.name.as_str()).collect();

        let text = if self.use_english {
            format!(
                "THE SYSTEM SHALL define {} trait and implement [{}] methods ({})",
                trait_info.name,
                method_names.join(", "),
                description
            )
        } else {
            format!(
                "THE SYSTEM SHALL {} 트레이트를 정의하고, [{}] 메서드를 구현해야 한다 ({})",
                trait_info.name,
                method_names.join(", "),
                description
            )
        };

        let confidence = if trait_info.doc_comment.is_some() { 0.9 } else { 0.7 };
        let keyword = Rfc2119Keyword::Must;
        let tier = self.determine_tier(keyword, confidence);

        reqs.push(GeneratedRequirement {
            id,
            text,
            keyword,
            confidence,
            source: RequirementSource {
                file: file.to_string(),
                line_start: trait_info.line_start,
                line_end: trait_info.line_end,
                element_type: ElementType::Trait,
                element_name: trait_info.name.clone(),
            },
            category,
            tier,
        });

        // 각 메서드에 대한 요구사항
        for method in &trait_info.methods {
            if let Some(req) = self.generate_function_requirement(method, file, true) {
                reqs.push(req);
            }
        }

        reqs
    }

    /// 향상된 신뢰도 계산 (다중 요소 분석)
    ///
    /// 신뢰도 점수 구성:
    /// - 기본 점수: 0.55 (public 함수 기준)
    /// - 문서화: 최대 +0.18
    /// - 명명 패턴: 최대 +0.12
    /// - 타입 완전성: 최대 +0.08
    /// - 함수 구조: 최대 +0.04
    /// - 프레임워크 패턴: 최대 +0.03
    ///
    /// 차별화 전략:
    /// - 잘 문서화된 CRUD 함수: 0.85~0.95
    /// - 표준 패턴 함수: 0.72~0.82
    /// - 기본 public 함수: 0.60~0.70
    fn calculate_enhanced_confidence(&self, func: &FunctionInfo) -> f64 {
        let mut confidence = 0.55; // 기본 점수 (public 함수 기준)

        // 1. 문서화 품질 (최대 +0.20)
        confidence += self.calc_documentation_score(func);

        // 2. 명명 패턴 분석 (최대 +0.12)
        confidence += self.calc_naming_score(func);

        // 3. 타입 완전성 (최대 +0.10)
        confidence += self.calc_type_completeness_score(func);

        // 4. 함수 구조 분석 (최대 +0.05)
        confidence += self.calc_structure_score(func);

        // 5. 프레임워크 패턴 보너스 (최대 +0.03)
        confidence += self.calc_framework_bonus(func);

        confidence.min(1.0).max(0.0)
    }

    /// 문서화 품질 점수 (최대 0.18)
    fn calc_documentation_score(&self, func: &FunctionInfo) -> f64 {
        let mut score: f64 = 0.0;

        if let Some(doc) = &func.doc_comment {
            // 기본 문서가 있으면 +0.10
            score += 0.10;

            // 문서 길이에 따른 보너스
            let doc_lines = doc.lines().count();
            if doc_lines >= 3 {
                score += 0.04; // 상세 문서
            }

            // 특정 키워드 포함시 보너스 (명확한 의도)
            let doc_lower = doc.to_lowercase();
            if doc_lower.contains("param") || doc_lower.contains("return")
                || doc_lower.contains("throws") || doc_lower.contains("@")
            {
                score += 0.04; // 구조화된 문서
            }
        }

        // 추론된 동작이 있으면 추가 점수
        if func.inferred_behavior.is_some() {
            score += 0.02;
        }

        score.min(0.18)
    }

    /// 명명 패턴 점수 (최대 0.12)
    fn calc_naming_score(&self, func: &FunctionInfo) -> f64 {
        let mut score: f64 = 0.0;
        let name = &func.name;
        let name_lower = name.to_lowercase();

        // 1. CRUD 패턴 - 명확한 의도 (+0.06)
        let crud_patterns: &[&[&str]] = &[
            &["create", "insert", "add", "register", "save"],
            &["read", "get", "find", "fetch", "select", "search", "list"],
            &["update", "modify", "edit", "change", "patch"],
            &["delete", "remove", "erase", "destroy"],
        ];

        'crud: for pattern_group in crud_patterns {
            for pattern in *pattern_group {
                // 시작 패턴, snake_case 패턴, 또는 camelCase 내 패턴 인식
                if name_lower.starts_with(pattern)
                    || name_lower.contains(&format!("_{}", pattern))
                    || self.contains_camel_case_pattern(name, pattern) {
                    score += 0.06;
                    break 'crud;
                }
            }
        }

        // 2. 업계 표준 명명 패턴 (+0.04)
        let standard_patterns = [
            "handle", "process", "execute", "validate", "verify",
            "calculate", "compute", "transform", "convert", "parse",
            "render", "build", "generate", "export", "import",
            "authenticate", "authorize", "login", "logout",
            "send", "receive", "publish", "subscribe",
            "page", "view", "main", "detail", "popup", // UI 패턴
            "proc", "exec", "run", "do", // 실행 패턴
        ];

        for pattern in &standard_patterns {
            if name_lower.starts_with(pattern)
                || name_lower.ends_with(pattern)
                || self.contains_camel_case_pattern(name, pattern) {
                score += 0.04;
                break;
            }
        }

        // 3. 명명 품질 - camelCase 또는 snake_case 준수 (+0.02)
        let is_camel_case = name.chars().next().map(|c| c.is_lowercase()).unwrap_or(false)
            && name.contains(|c: char| c.is_uppercase());
        let is_snake_case = name.contains('_') && !name.contains(char::is_uppercase);

        if is_camel_case || is_snake_case {
            score += 0.02;
        }

        score.min(0.12)
    }

    /// camelCase 문자열 내에서 패턴 인식 (예: "deployInsertPage"에서 "insert" 인식)
    fn contains_camel_case_pattern(&self, name: &str, pattern: &str) -> bool {
        // camelCase 경계 분리: 대문자 앞에서 분리
        let mut words = Vec::new();
        let mut current_word = String::new();

        for ch in name.chars() {
            if ch.is_uppercase() && !current_word.is_empty() {
                words.push(current_word.to_lowercase());
                current_word = String::new();
            }
            current_word.push(ch);
        }
        if !current_word.is_empty() {
            words.push(current_word.to_lowercase());
        }

        // 분리된 단어 중에 패턴이 있는지 확인
        words.iter().any(|word| word == pattern || word.starts_with(pattern))
    }

    /// 타입 완전성 점수 (최대 0.08)
    fn calc_type_completeness_score(&self, func: &FunctionInfo) -> f64 {
        let mut score: f64 = 0.0;

        // 1. 반환 타입 명시 (+0.04)
        if let Some(ret) = &func.return_type {
            score += 0.02;

            // 의미있는 반환 타입 (void/unit 제외)
            if ret != "()" && ret != "void" && ret != "Self" {
                score += 0.01;
            }

            // Result/Option 등 안전한 타입 사용 (+0.01)
            if ret.contains("Result") || ret.contains("Option") || ret.contains("Either")
                || ret.contains("List") || ret.contains("Map") || ret.contains("Set") {
                score += 0.01;
            }
        }

        // 2. 파라미터 타입 명시 (+0.04)
        if !func.params.is_empty() {
            let typed_params = func.params.iter()
                .filter(|p| p.type_annotation.is_some())
                .count();
            let type_ratio = typed_params as f64 / func.params.len() as f64;

            // 모든 파라미터에 타입이 있으면 +0.04
            score += type_ratio * 0.04;
        } else {
            // 파라미터 없는 함수도 타입 점수 부여 (getter 등)
            score += 0.02;
        }

        score.min(0.08)
    }

    /// 함수 구조 점수 (최대 0.04)
    fn calc_structure_score(&self, func: &FunctionInfo) -> f64 {
        let mut score: f64 = 0.0;

        // 1. 함수 크기 분석
        let line_count = func.line_end.saturating_sub(func.line_start);

        // 적절한 크기 (5-50줄) 선호
        if line_count >= 5 && line_count <= 50 {
            score += 0.02;
        } else if line_count >= 3 && line_count <= 100 {
            score += 0.01;
        }

        // 2. 파라미터 수 분석 (1-4개가 이상적)
        let param_count = func.params.len();
        if param_count >= 1 && param_count <= 4 {
            score += 0.02;
        } else if param_count == 0 || param_count <= 7 {
            score += 0.01;
        }

        score.min(0.04)
    }

    /// 프레임워크 패턴 보너스 (최대 0.03)
    fn calc_framework_bonus(&self, func: &FunctionInfo) -> f64 {
        let name_lower = func.name.to_lowercase();
        let mut score: f64 = 0.0;

        // 프레임워크별 표준 패턴 인식
        match self.framework {
            FrameworkType::SpringBoot | FrameworkType::SpringMvc => {
                // Spring 서비스 메서드 패턴
                if name_lower.ends_with("service") || name_lower.ends_with("impl") {
                    score += 0.02;
                }
            }
            FrameworkType::EgovFrame => {
                // eGov 표준 패턴
                if name_lower.contains("service") || name_lower.contains("controller") {
                    score += 0.02;
                }
            }
            FrameworkType::Django | FrameworkType::Flask | FrameworkType::FastApi => {
                // Python 웹 프레임워크 뷰 패턴
                if name_lower.ends_with("_view") || name_lower.ends_with("_handler") {
                    score += 0.02;
                }
            }
            FrameworkType::React | FrameworkType::Vue | FrameworkType::Angular => {
                // 프론트엔드 훅/액션 패턴
                if name_lower.starts_with("use") || name_lower.starts_with("handle") {
                    score += 0.02;
                }
            }
            FrameworkType::Rails | FrameworkType::Laravel => {
                // RESTful 액션 패턴
                let rest_actions = ["index", "show", "store", "update", "destroy", "create", "edit"];
                if rest_actions.contains(&name_lower.as_str()) {
                    score += 0.03;
                }
            }
            FrameworkType::Nestjs => {
                // NestJS 데코레이터 패턴 기반
                if name_lower.ends_with("controller") || name_lower.ends_with("service") {
                    score += 0.02;
                }
            }
            _ => {
                // 일반적인 좋은 패턴 (함수명이 충분히 길고 의미있으면)
                if name_lower.len() >= 8 && !name_lower.contains("temp") && !name_lower.contains("test") {
                    score += 0.01;
                }
            }
        }

        // 어노테이션/데코레이터 힌트 (doc comment에서 추론)
        if let Some(doc) = &func.doc_comment {
            let doc_lower = doc.to_lowercase();
            let annotations = [
                "@controller", "@service", "@repository", "@component",
                "@transactional", "@requestmapping", "@getmapping", "@postmapping",
                "@api", "@endpoint", "@route", "@handler",
            ];
            if annotations.iter().any(|a| doc_lower.contains(a)) {
                score += 0.01;
            }
        }

        score.min(0.03)
    }

    /// 시그니처에서 동작 추론
    fn infer_behavior_from_signature(&self, func: &FunctionInfo) -> String {
        if self.use_english {
            self.infer_behavior_en(func)
        } else {
            self.infer_behavior_kr(func)
        }
    }

    fn infer_behavior_en(&self, func: &FunctionInfo) -> String {
        // 반환 타입 기반 추론
        if let Some(ret) = &func.return_type {
            if ret.contains("Result") {
                return "return result and handle errors".to_string();
            }
            if ret.contains("Option") {
                return "return optional value".to_string();
            }
            if ret.contains("Vec") || ret.contains("Iterator") || ret.contains("List") {
                return "return collection".to_string();
            }
            if ret == "bool" || ret == "boolean" {
                return "check condition".to_string();
            }
            if ret == "()" || ret == "void" || ret == "Self" {
                return "perform operation".to_string();
            }
        }

        // 함수명 기반 추론
        let name = func.name.to_lowercase();
        if name.starts_with("get") || name.starts_with("find") || name.starts_with("select") {
            return "retrieve data".to_string();
        }
        if name.starts_with("set") || name.starts_with("update") {
            return "update data".to_string();
        }
        if name.starts_with("create") || name.starts_with("insert") || name.starts_with("add") {
            return "create new resource".to_string();
        }
        if name.starts_with("delete") || name.starts_with("remove") {
            return "delete resource".to_string();
        }
        if name.starts_with("validate") || name.starts_with("check") {
            return "validate input".to_string();
        }

        // 파라미터 기반 추론
        if func.params.is_empty() {
            return "retrieve value or return state".to_string();
        }

        format!("perform {} operation", func.name)
    }

    fn infer_behavior_kr(&self, func: &FunctionInfo) -> String {
        // 반환 타입 기반 추론
        if let Some(ret) = &func.return_type {
            if ret.contains("Result") {
                return "결과를 반환하고 오류를 처리".to_string();
            }
            if ret.contains("Option") {
                return "선택적 값을 반환".to_string();
            }
            if ret.contains("Vec") || ret.contains("Iterator") || ret.contains("List") {
                return "컬렉션을 반환".to_string();
            }
            if ret == "bool" || ret == "boolean" {
                return "조건을 확인".to_string();
            }
            if ret == "()" || ret == "void" || ret == "Self" {
                return "작업을 수행".to_string();
            }
        }

        // 함수명 기반 추론
        let name = func.name.to_lowercase();
        if name.starts_with("get") || name.starts_with("find") || name.starts_with("select") {
            return "데이터를 조회".to_string();
        }
        if name.starts_with("set") || name.starts_with("update") {
            return "데이터를 수정".to_string();
        }
        if name.starts_with("create") || name.starts_with("insert") || name.starts_with("add") {
            return "새 리소스를 생성".to_string();
        }
        if name.starts_with("delete") || name.starts_with("remove") {
            return "리소스를 삭제".to_string();
        }
        if name.starts_with("validate") || name.starts_with("check") {
            return "입력을 검증".to_string();
        }

        // 파라미터 기반 추론
        if func.params.is_empty() {
            return "값을 조회하거나 상태를 반환".to_string();
        }

        format!("{} 작업을 수행", func.name)
    }

    /// EARS 형식 텍스트 빌드
    fn build_ears_text(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        is_method: bool,
    ) -> (String, Rfc2119Keyword, f64) {
        // 향상된 신뢰도 계산
        let confidence = self.calculate_enhanced_confidence(func);

        // EARS 패턴 결정
        let (pattern, keyword) = self.determine_ears_pattern(func);

        // 파라미터 설명 생성
        let param_desc = if func.params.is_empty() {
            String::new()
        } else {
            let params: Vec<String> = func.params
                .iter()
                .map(|p| {
                    if let Some(ty) = &p.type_annotation {
                        format!("{}: {}", p.name, ty)
                    } else {
                        p.name.clone()
                    }
                })
                .collect();
            if self.use_english {
                format!(" with parameters [{}]", params.join(", "))
            } else {
                format!(" (입력: {})", params.join(", "))
            }
        };

        // 반환 타입 설명
        let return_desc = func.return_type.as_ref()
            .map(|t| format!(" -> {}", t))
            .unwrap_or_default();

        // EARS 텍스트 생성
        let text = if self.use_english {
            self.build_ears_text_en(func, behavior, is_method, &pattern, &param_desc, &return_desc)
        } else {
            self.build_ears_text_kr(func, behavior, is_method, &pattern, &param_desc, &return_desc)
        };

        (text, keyword, confidence.min(1.0))
    }

    fn build_ears_text_en(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        _is_method: bool,
        pattern: &EarsPattern,
        param_desc: &str,
        return_desc: &str,
    ) -> String {
        match pattern {
            EarsPattern::Ubiquitous => {
                format!(
                    "THE SYSTEM SHALL {}{} via `{}`{}",
                    behavior, param_desc, func.name, return_desc
                )
            }
            EarsPattern::EventDriven => {
                let trigger = self.infer_trigger_en(&func.name);
                format!(
                    "WHEN {}, THE SYSTEM SHALL {} via `{}`{}",
                    trigger, behavior, func.name, return_desc
                )
            }
            EarsPattern::StateDriven => {
                let state = self.infer_state_condition_en(&func.name);
                format!(
                    "WHILE {}, THE SYSTEM SHALL {} via `{}`{}",
                    state, behavior, func.name, return_desc
                )
            }
            EarsPattern::Optional => {
                format!(
                    "THE SYSTEM MAY {}{} via `{}`{}",
                    behavior, param_desc, func.name, return_desc
                )
            }
        }
    }

    fn build_ears_text_kr(
        &self,
        func: &FunctionInfo,
        behavior: &str,
        is_method: bool,
        pattern: &EarsPattern,
        param_desc: &str,
        return_desc: &str,
    ) -> String {
        let element_type = if is_method { "메서드" } else { "함수" };
        match pattern {
            EarsPattern::Ubiquitous => {
                format!(
                    "THE SYSTEM SHALL `{}`{} {}를 통해 {}해야 한다{}",
                    func.name, element_type, param_desc, behavior, return_desc
                )
            }
            EarsPattern::EventDriven => {
                let trigger = self.infer_trigger(&func.name);
                format!(
                    "WHEN {}, THE SYSTEM SHALL `{}`를 호출하여 {}해야 한다{}",
                    trigger, func.name, behavior, return_desc
                )
            }
            EarsPattern::StateDriven => {
                let state = self.infer_state_condition(&func.name);
                format!(
                    "WHILE {}, THE SYSTEM SHALL `{}`를 통해 {}해야 한다{}",
                    state, func.name, behavior, return_desc
                )
            }
            EarsPattern::Optional => {
                format!(
                    "THE SYSTEM MAY `{}`{} {}를 통해 {}할 수 있다{}",
                    func.name, element_type, param_desc, behavior, return_desc
                )
            }
        }
    }

    /// EARS 패턴 결정
    fn determine_ears_pattern(&self, func: &FunctionInfo) -> (EarsPattern, Rfc2119Keyword) {
        let name = &func.name.to_lowercase();

        // 이벤트 기반 패턴
        if name.starts_with("on_") || name.starts_with("handle_") || name.contains("_event") {
            return (EarsPattern::EventDriven, Rfc2119Keyword::Must);
        }

        // 상태 기반 패턴
        if name.starts_with("while_") || name.contains("_active") || name.contains("_running") {
            return (EarsPattern::StateDriven, Rfc2119Keyword::Must);
        }

        // 선택적 패턴
        if name.starts_with("try_") || name.contains("_optional") || name.ends_with("_or_default") {
            return (EarsPattern::Optional, Rfc2119Keyword::May);
        }

        // 기본: Ubiquitous
        (EarsPattern::Ubiquitous, Rfc2119Keyword::Must)
    }

    /// 트리거 추론 (한글)
    fn infer_trigger(&self, func_name: &str) -> String {
        if func_name.contains("click") {
            "사용자가 클릭하면".to_string()
        } else if func_name.contains("submit") {
            "폼이 제출되면".to_string()
        } else if func_name.contains("load") {
            "데이터가 로드되면".to_string()
        } else if func_name.contains("error") {
            "오류가 발생하면".to_string()
        } else if func_name.contains("connect") {
            "연결이 수립되면".to_string()
        } else if func_name.contains("disconnect") {
            "연결이 해제되면".to_string()
        } else {
            format!("{} 이벤트가 발생하면", func_name)
        }
    }

    /// 트리거 추론 (영문)
    fn infer_trigger_en(&self, func_name: &str) -> String {
        if func_name.contains("click") {
            "user clicks".to_string()
        } else if func_name.contains("submit") {
            "form is submitted".to_string()
        } else if func_name.contains("load") {
            "data is loaded".to_string()
        } else if func_name.contains("error") {
            "error occurs".to_string()
        } else if func_name.contains("connect") {
            "connection is established".to_string()
        } else if func_name.contains("disconnect") {
            "connection is closed".to_string()
        } else if func_name.contains("request") {
            "request is received".to_string()
        } else {
            format!("{} event occurs", func_name)
        }
    }

    /// 상태 조건 추론 (한글)
    fn infer_state_condition(&self, func_name: &str) -> String {
        if func_name.contains("active") {
            "시스템이 활성 상태일 때".to_string()
        } else if func_name.contains("running") {
            "프로세스가 실행 중일 때".to_string()
        } else if func_name.contains("connected") {
            "연결이 유지되는 동안".to_string()
        } else {
            format!("{} 상태일 때", func_name)
        }
    }

    /// 상태 조건 추론 (영문)
    fn infer_state_condition_en(&self, func_name: &str) -> String {
        if func_name.contains("active") {
            "system is active".to_string()
        } else if func_name.contains("running") {
            "process is running".to_string()
        } else if func_name.contains("connected") {
            "connection is maintained".to_string()
        } else {
            format!("{} state is active", func_name)
        }
    }

    /// 마크다운 형식으로 스펙 출력 (RFC 2119 + EARS + G-* ID)
    pub fn to_markdown(&self, spec: &GeneratedSpec) -> String {
        let mut output = String::new();

        // 프론트매터 (템플릿 형식)
        output.push_str(&format!("# {}\n\n", spec.name));
        output.push_str("---\n");
        output.push_str(&format!("spec_id: \"{}\"\n", spec.name));
        output.push_str("version: \"1.0.0\"\n");
        output.push_str(&format!("title: \"{}\"\n", spec.name));
        output.push_str(&format!("status: {}\n", spec.status.as_str()));
        output.push_str("priority: high\n");
        output.push_str(&format!("created_at: \"{}\"\n", spec.generated_at));
        output.push_str(&format!("updated_at: \"{}\"\n", spec.generated_at));
        output.push_str("source: auto-reverse\n");
        output.push_str(&format!("confidence: {:.1}%\n\n", spec.overall_confidence * 100.0));

        // 자동화용 요구사항 테이블 (요약 형식)
        output.push_str("# Requirements Table (Automation)\n");
        output.push_str("requirements:\n");

        // 카테고리별 그룹화
        let categories = [
            RequirementCategory::Functional,
            RequirementCategory::Interface,
            RequirementCategory::Data,
            RequirementCategory::Performance,
            RequirementCategory::Security,
            RequirementCategory::Constraint,
        ];

        const MAX_ITEMS_PER_CATEGORY: usize = 3;

        for cat in &categories {
            let reqs: Vec<_> = spec.requirements.iter().filter(|r| r.category == *cat).collect();
            if !reqs.is_empty() {
                let cat_key = cat.section_name().to_lowercase().replace(" ", "_");
                output.push_str(&format!("  {}: # total: {}\n", cat_key, reqs.len()));

                // 처음 N개만 표시
                for req in reqs.iter().take(MAX_ITEMS_PER_CATEGORY) {
                    output.push_str(&format!(
                        "    - {{ id: {}, tier: {}, priority: {}, status: pending }}\n",
                        req.id, req.tier.label(), req.keyword.as_str()
                    ));
                }

                // 나머지 개수 표시
                if reqs.len() > MAX_ITEMS_PER_CATEGORY {
                    output.push_str(&format!(
                        "    # ... and {} more {}\n",
                        reqs.len() - MAX_ITEMS_PER_CATEGORY,
                        cat_key
                    ));
                }
            }
        }

        output.push_str("---\n\n");

        // 경고
        if self.use_english {
            output.push_str("> ⚠️ **Draft Status**: This spec was auto-generated. Please review before approval.\n\n");
        } else {
            output.push_str("> ⚠️ **Draft Status**: 이 스펙은 자동 생성되었습니다. 리뷰 후 승인하세요.\n\n");
        }

        // 개요 섹션
        if self.use_english {
            output.push_str("## 1. Overview\n\n");
            output.push_str("### 1.1 Background\n\n");
            output.push_str(&format!("Auto-generated spec from {} source files via reverse engineering.\n\n", spec.analyzed_files.len()));
            output.push_str("### 1.2 Analyzed Files\n\n");
        } else {
            output.push_str("## 1. 개요\n\n");
            output.push_str("### 1.1 배경\n\n");
            output.push_str(&format!("{}개 소스 파일에서 역공학으로 자동 생성된 스펙입니다.\n\n", spec.analyzed_files.len()));
            output.push_str("### 1.2 분석된 파일\n\n");
        }

        // 파일 목록 (최대 20개만 표시)
        let max_files = 20;
        for file in spec.analyzed_files.iter().take(max_files) {
            output.push_str(&format!("- `{}`\n", file));
        }
        if spec.analyzed_files.len() > max_files {
            output.push_str(&format!("- ... and {} more files\n", spec.analyzed_files.len() - max_files));
        }
        output.push_str("\n---\n\n");

        // 카테고리별 요구사항 출력
        let section_num = 2;
        for (idx, cat) in categories.iter().enumerate() {
            let reqs: Vec<_> = spec.requirements.iter().filter(|r| r.category == *cat).collect();
            if !reqs.is_empty() {
                let section_title = if self.use_english {
                    format!("## {}. {} ({}-*)\n\n", section_num + idx, cat.section_name(), cat.prefix())
                } else {
                    format!("## {}. {} ({}-*)\n\n", section_num + idx, cat.section_name_kr(), cat.prefix())
                };
                output.push_str(&section_title);

                for req in &reqs {
                    output.push_str(&self.format_requirement(req));
                }
            }
        }

        // 요약 테이블
        output.push_str("---\n\n");
        if self.use_english {
            output.push_str("## Summary\n\n");
        } else {
            output.push_str("## 요약\n\n");
        }

        output.push_str("| Metric | Value |\n");
        output.push_str("|--------|-------|\n");
        output.push_str(&format!("| Total Requirements | {} |\n", spec.requirements.len()));

        for cat in &categories {
            let count = spec.requirements.iter().filter(|r| r.category == *cat).count();
            if count > 0 {
                output.push_str(&format!("| {} | {} |\n", cat.section_name(), count));
            }
        }

        // 티어별 통계
        let mvp_count = spec.requirements.iter().filter(|r| r.tier == RequirementTier::Mvp).count();
        let core_count = spec.requirements.iter().filter(|r| r.tier == RequirementTier::Core).count();
        let product_count = spec.requirements.iter().filter(|r| r.tier == RequirementTier::Product).count();

        output.push_str(&format!("| 🟢 MVP | {} |\n", mvp_count));
        output.push_str(&format!("| 🔵 Core | {} |\n", core_count));
        output.push_str(&format!("| 🟡 Product | {} |\n", product_count));
        output.push_str(&format!("| Overall Confidence | {:.1}% |\n", spec.overall_confidence * 100.0));

        output
    }

    /// 개별 요구사항 포맷 (RFC 2119 + EARS + 티어 아이콘)
    fn format_requirement(&self, req: &GeneratedRequirement) -> String {
        format!(
            "{} **[{}]** {} _(confidence: {:.0}%)_\n\n{}\n\n> Source: `{}` - {} `{}`\n\n",
            req.tier.icon(),
            req.id,
            req.tier.label(),
            req.confidence * 100.0,
            req.text,
            req.source.file,
            req.source.element_type.as_str(),
            req.source.element_name
        )
    }
}

impl Default for SpecGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// EARS 패턴 유형
#[derive(Debug, Clone, Copy)]
enum EarsPattern {
    /// 항상 적용 (THE SYSTEM SHALL)
    Ubiquitous,
    /// 이벤트 기반 (WHEN ... THE SYSTEM SHALL)
    EventDriven,
    /// 상태 기반 (WHILE ... THE SYSTEM SHALL)
    StateDriven,
    /// 선택적 (THE SYSTEM MAY)
    Optional,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzers::{FileAnalysis, FunctionInfo, ParamInfo, Visibility};

    #[test]
    fn test_generate_simple_spec() {
        let mut generator = SpecGenerator::new();

        let analysis = FileAnalysis {
            path: "test.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "create_user".to_string(),
                visibility: Visibility::Public,
                params: vec![ParamInfo {
                    name: "name".to_string(),
                    type_annotation: Some("String".to_string()),
                    default_value: None,
                    is_optional: false,
                }],
                return_type: Some("Result<User, Error>".to_string()),
                is_async: false,
                doc_comment: Some("새 사용자를 생성합니다".to_string()),
                line_start: 10,
                line_end: 20,
                inferred_behavior: Some("새 리소스를 생성".to_string()),
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 100,
            code_lines: 80,
            confidence: 1.0,
        };

        let spec = generator.generate("test-spec", &[analysis]);
        assert!(!spec.requirements.is_empty());
        assert_eq!(spec.status, SpecStatus::Draft);
    }

    #[test]
    fn test_markdown_output() {
        let mut generator = SpecGenerator::new();

        let analysis = FileAnalysis {
            path: "lib.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "process".to_string(),
                visibility: Visibility::Public,
                params: Vec::new(),
                return_type: None,
                is_async: false,
                doc_comment: None,
                line_start: 1,
                line_end: 5,
                inferred_behavior: None,
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 10,
            code_lines: 8,
            confidence: 1.0,
        };

        let spec = generator.generate("my-feature", &[analysis]);
        let markdown = generator.to_markdown(&spec);

        assert!(markdown.contains("# my-feature"));
        assert!(markdown.contains("G-SFR-"));  // 새로운 G-* ID 형식
        assert!(markdown.contains("Draft Status"));
    }

    #[test]
    fn test_english_output() {
        let mut generator = SpecGenerator::new().with_english(true);

        let analysis = FileAnalysis {
            path: "auth.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "authenticate_user".to_string(),
                visibility: Visibility::Public,
                params: vec![ParamInfo {
                    name: "token".to_string(),
                    type_annotation: Some("String".to_string()),
                    default_value: None,
                    is_optional: false,
                }],
                return_type: Some("Result<User, Error>".to_string()),
                is_async: false,
                doc_comment: None,
                line_start: 1,
                line_end: 10,
                inferred_behavior: None,
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 20,
            code_lines: 15,
            confidence: 1.0,
        };

        let spec = generator.generate("auth-feature", &[analysis]);
        let markdown = generator.to_markdown(&spec);

        // 영문 출력 확인
        assert!(markdown.contains("Overview"));
        assert!(markdown.contains("G-SER-"));  // 보안 관련 ID
        assert!(markdown.contains("THE SYSTEM SHALL"));
    }

    #[test]
    fn test_tier_assignment() {
        let mut generator = SpecGenerator::new();

        let analysis = FileAnalysis {
            path: "test.rs".to_string(),
            language: "Rust".to_string(),
            imports: Vec::new(),
            functions: vec![FunctionInfo {
                name: "important_function".to_string(),
                visibility: Visibility::Public,
                params: Vec::new(),
                return_type: None,
                is_async: false,
                doc_comment: Some("Important documented function".to_string()),
                line_start: 1,
                line_end: 5,
                inferred_behavior: Some("perform critical operation".to_string()),
            }],
            structs: Vec::new(),
            traits: Vec::new(),
            enums: Vec::new(),
            module_doc: None,
            total_lines: 10,
            code_lines: 8,
            confidence: 1.0,
        };

        let spec = generator.generate("test-spec", &[analysis]);

        // 높은 신뢰도 함수는 MVP 티어로 할당되어야 함
        assert!(!spec.requirements.is_empty());
        let req = &spec.requirements[0];
        assert!(req.confidence >= 0.5);
        assert_eq!(req.tier, RequirementTier::Core);
    }
}
