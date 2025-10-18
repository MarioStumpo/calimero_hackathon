use calimero_sdk::{
    app,
    storage::UnorderedMap,
};
use calimero_sdk::borsh::{BorshSerialize, BorshDeserialize};
use calimero_sdk::serde::{Serialize, Deserialize};
use thiserror::Error;

#[derive(Debug, Clone, BorshSerialize, BorshDeserialize, Serialize, Deserialize)]
#[borsh(crate = "calimero_sdk::borsh")]
#[serde(crate = "calimero_sdk::serde")]
pub struct PlayerProfile {
    pub id: String,
    pub name: String,
    pub age: u32,
    pub position: String,
    pub sub_position: String,
    pub team: String,
    pub league: String,
    pub nationality: String,
    pub height: f32,
    pub weight: f32,
    pub raw_data: Vec<String>, // Store raw Excel data as JSON strings
    pub created_at: u64,
}

#[derive(Debug, Error, Serialize)]
#[error(transparent)]
pub enum Error {
    #[error("player not found: {0}")]
    PlayerNotFound(String),
}

#[app::state(emits = for<'a> Event<'a>)]
pub struct FootballScoutingTool {
    players: UnorderedMap<String, PlayerProfile>,
    next_player_id: u32,
}

#[app::event]
pub enum Event<'a> {
    PlayerAdded { player_id: &'a str, name: &'a str },
    PlayerUpdated { player_id: &'a str, name: &'a str },
    PlayerRemoved { player_id: &'a str },
}

#[app::logic]
impl FootballScoutingTool {
    #[app::init]
    pub fn init() -> FootballScoutingTool {
        FootballScoutingTool {
            players: UnorderedMap::new(),
            next_player_id: 1,
        }
    }

    pub fn add_player(&mut self, mut profile: PlayerProfile) -> app::Result<String> {
        let player_id = if profile.id.is_empty() {
            let new_id = self.next_player_id.to_string();
            self.next_player_id += 1;
            new_id
        } else {
            profile.id.clone()
        };

        profile.id = player_id.clone();
        profile.created_at = calimero_storage::env::time_now();
        
        if profile.raw_data.is_empty() {
            profile.raw_data = Vec::new();
        }

        app::log!("Adding player: {} with ID: {}", profile.name, player_id);

        self.players.insert(player_id.clone(), profile.clone())?;

        app::emit!(Event::PlayerAdded {
            player_id: &player_id,
            name: &profile.name,
        });

        Ok(player_id)
    }

    pub fn get_player(&self, player_id: &str) -> app::Result<Option<PlayerProfile>> {
        app::log!("Getting player: {}", player_id);
        self.players.get(player_id).map_err(Into::into)
    }

    pub fn get_all_players(&self) -> app::Result<Vec<PlayerProfile>> {
        app::log!("Getting all players");
        let mut players = Vec::new();
        for (_, player) in self.players.iter() {
            players.push(player);
        }
        Ok(players)
    }

    pub fn update_player(&mut self, player_id: String, profile: PlayerProfile) -> app::Result<()> {
        app::log!("=== UPDATE_PLAYER CALLED ===");
        app::log!("Player ID: {}", player_id);
        app::log!("Profile name: {}", profile.name);
        app::log!("Raw data count: {}", profile.raw_data.len());
        
        if !self.players.contains(&player_id)? {
            app::log!("Player not found: {}", player_id);
            app::bail!(Error::PlayerNotFound(&player_id));
        }

        let mut updated_profile = profile;
        updated_profile.id = player_id.clone();
        
        app::log!("Updated profile ID: {}", updated_profile.id);
        app::log!("Updated profile raw data count: {}", updated_profile.raw_data.len());
        
        // Log the raw data being received
        if !updated_profile.raw_data.is_empty() {
            app::log!("First raw data received: {}", updated_profile.raw_data[0]);
        }
        
        app::log!("About to insert player with {} raw data entries", updated_profile.raw_data.len());
        self.players.insert(player_id.clone(), updated_profile.clone())?;
        app::log!("Player inserted successfully");

        app::emit!(Event::PlayerUpdated {
            player_id: &player_id,
            name: &updated_profile.name,
        });

        app::log!("=== UPDATE_PLAYER COMPLETED ===");
        Ok(())
    }

    pub fn remove_player(&mut self, player_id: String) -> app::Result<()> {
        app::log!("Removing player: {}", player_id);
        
        if !self.players.contains(&player_id)? {
            app::bail!(Error::PlayerNotFound(&player_id));
        }
        
        self.players.remove(&player_id)?;
        
        app::emit!(Event::PlayerRemoved { player_id: &player_id });
        
        Ok(())
    }

    pub fn search_players(&self, query: String) -> app::Result<Vec<PlayerProfile>> {
        app::log!("Searching players with query: {}", query);
        let mut results = Vec::new();
        
        for (_, player) in self.players.iter() {
            if player.name.to_lowercase().contains(&query.to_lowercase()) {
                results.push(player);
            }
        }
        
        Ok(results)
    }
}