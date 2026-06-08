use std::sync::Arc;

use sqlx::PgPool;

use crate::{
    config::AppConfig,
    features::{
        agents::CreationAgentService,
        auth::AuthService,
        blueprints::BlueprintService,
        chapters::ChapterService,
        characters::CharacterService,
        forces::ForceService,
        foreshadowings::ForeshadowingService,
        generation_logs::GenerationLogService,
        items::ItemService,
        locations::LocationService,
        novels::NovelService,
        outlines::OutlineService,
        plot_points::PlotPointService,
        system::{SystemService, SystemSettingRepository},
        tools::ToolService,
        users::{SharedUserRepository, UserRepository, UserService},
        world_settings::WorldSettingService,
    },
    pkg::{ai::AiService, jwt::JwtService},
};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub auth: AuthService,
    pub users: UserService,
    pub novels: NovelService,
    pub outlines: OutlineService,
    pub chapters: ChapterService,
    pub forces: ForceService,
    pub characters: CharacterService,
    pub world_settings: WorldSettingService,
    pub locations: LocationService,
    pub items: ItemService,
    pub plot_points: PlotPointService,
    pub foreshadowings: ForeshadowingService,
    pub generation_logs: GenerationLogService,
    pub system: SystemService,
    pub blueprints: BlueprintService,
    pub tools: ToolService,
    pub creation_agents: CreationAgentService,
}

impl AppState {
    pub fn new(config: AppConfig, db: PgPool) -> Self {
        let user_repository: SharedUserRepository = Arc::new(UserRepository::new(db.clone()));
        let jwt_service = JwtService::new(
            config.auth.jwt_secret.clone(),
            config.auth.jwt_issuer.clone(),
            config.auth.jwt_audience.clone(),
            config.auth.access_ttl_secs,
        );

        let novel_repo = crate::features::novels::NovelRepository::new(db.clone());
        let outline_repo = crate::features::outlines::OutlineRepository::new(db.clone());
        let chapter_repo = crate::features::chapters::ChapterRepository::new(db.clone());
        let force_repo = crate::features::forces::ForceRepository::new(db.clone());
        let character_repo = crate::features::characters::CharacterRepository::new(db.clone());
        let world_setting_repo =
            crate::features::world_settings::WorldSettingRepository::new(db.clone());
        let location_repo = crate::features::locations::LocationRepository::new(db.clone());
        let item_repo = crate::features::items::ItemRepository::new(db.clone());
        let plot_point_repo = crate::features::plot_points::PlotPointRepository::new(db.clone());
        let foreshadowing_repo =
            crate::features::foreshadowings::ForeshadowingRepository::new(db.clone());
        let generation_log_repo =
            crate::features::generation_logs::GenerationLogRepository::new(db.clone());

        let users = UserService::new(user_repository.clone());
        let setting_repo = Arc::new(SystemSettingRepository::new(db.clone()));
        let auth = AuthService::new(
            user_repository,
            setting_repo.clone(),
            jwt_service,
            config.auth.session_ttl_secs,
        );
        let system = SystemService::new(setting_repo);
        let novels = NovelService::new(novel_repo.clone());
        let outlines = OutlineService::new(outline_repo.clone(), novel_repo.clone());
        let chapters = ChapterService::new(chapter_repo.clone(), novel_repo.clone());
        let forces = ForceService::new(force_repo.clone(), novel_repo.clone());
        let characters = CharacterService::new(character_repo.clone(), novel_repo.clone());
        let world_settings = WorldSettingService::new(world_setting_repo, novel_repo.clone());
        let locations = LocationService::new(location_repo, novel_repo.clone());
        let items = ItemService::new(item_repo, novel_repo.clone());
        let plot_points = PlotPointService::new(plot_point_repo, novel_repo.clone());
        let foreshadowings = ForeshadowingService::new(foreshadowing_repo, novel_repo.clone());
        let generation_logs = GenerationLogService::new(generation_log_repo, novel_repo);

        let tool_repo = crate::features::tools::ToolRepository::new(db.clone());
        let tools = ToolService::new(tool_repo);

        let blueprint_repo = crate::features::blueprints::BlueprintRepository::new(db.clone());
        let ai_service = AiService::new(&config.ai);
        let creation_agents =
            CreationAgentService::new(db.clone(), ai_service.clone(), config.ai.model.clone());
        let blueprints = BlueprintService::new(blueprint_repo, ai_service, tools.clone());

        Self {
            config: Arc::new(config),
            auth,
            users,
            novels,
            outlines,
            chapters,
            forces,
            characters,
            world_settings,
            locations,
            items,
            plot_points,
            foreshadowings,
            generation_logs,
            system,
            blueprints,
            tools,
            creation_agents,
        }
    }
}
