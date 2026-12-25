export const MESSAGES = {
    STATUS_BASE: {
        FAVORITE: "Marks this entry as a personal favorite",
        RATING: "Personal rating for the current entry",
        REVIEW: "Personal review, feedback, or impressions about consuming this entry",
    },
    WATCH_ENTRY: {
        WATCHED: "Indicates whether this entry has been watched",
        PROGRESS: "Current watch status and progress of the entry",
        EPISODE: "Last watched episode of the current entry",
    },
    READ_ENTRY: {
        PROGRESS: "Current reading status and progress of the entry",
        COMPLETED: "Whether the current entry has been fully completed or not",
        CHAPTER: "Last read chapter of the current entry",
    },
    USER_PROGRESS: {
        COMPLETED: "Entry has been fully completed",
        ON_HOLD: "Entry is temporarily paused",
        DROPPED: "Entry was abandoned before completion",
    },
    MEDIA_PROGRESS: {
        FINISHED:
            "The media has finished its original publication or broadcast",
    },
    WATCH_PROGRESS: {
        WATCHING: "Entry is currently being watched",
        PLAN_TO_WATCH: "Entry is planned to be watched",
        AIRING: "Entry is currently airing",
        UPCOMING: "Entry has not started airing yet",
        CANCELLED: "Entry will not continue airing",
    },
    READ_PROGRESS: {
        READING: "Entry is currently being read",
        PLAN_TO_READ: "Entry is planned to be read",
        PUBLISHING: "Entry is currently being published",
        DISCONTINUED: "Entry will not continue publication",
        ON_HIATUS: "Entry publication is temporarily paused",
    },
    ENTRY_RELATION: {
        PREQUEL: "The referenced entry is a prequel to the current entry",
        SEQUEL: "The referenced entry is a sequel to the current entry",
        UNIVERSE:
            "The current entry shares the same fictional universe as the referenced entry",
        AUTHOR: "The current entry shares the same author as the referenced entry",
        UNKNOWN:
            "The relationship is known to exist but has not been classified",
    },
    ENTRY_REFERENCE: {
        ID: "Stable identifier used for referencing this entry across the dataset",
        RELATION: "Describe the relation between entries",
    },
    ADAPTATION: {
        CHAPTER: "The last source chapter covered by the adaptation",
        VOLUME: "The last source volume covered by the adaptation",
        EPISODE:
            "The corresponding episode where the adaptation currently ends",
        NOTES: "Optional notes about the current status of the adaptation",
        ARC: "The last story arc covered by the adaptation",
    },
    ALIAS: {
        NAME: "Alternative name of the entry",
        LANG: "Language of the alternative name",
    },
    ENTRY: {
        ALIASES:
            "Alternative names for this entry, such as translations or abbreviations",
        ID: "Stable identifier used for referencing this entry across the dataset",
        REFERENCE:
            "References to other entries by id. Use this field when only a link is needed instead of embedding the full object",
        CHILDS: "Direct child entries of this node. Entries at the same depth level are interpreted as seasons of the same series. Nested children (children of children) represent spin-offs, side stories, or other extended universe content",
        RELATED:
            "Related entries that share the same universe or are connected conceptually, but are not part of the direct hierarchy.",
        STATUS: "Tracking information such as watch progress, reading progress, and personal notes",
        ADAPTED_UNTIL:
            "Shows how far this entry has been adapted into another medium",
        NOTES: "Optional contextual notes, metadata, or external details about the entry",
    },
    KIND: {
        JP: "Japanese",
        CH: "Chinese",
        KR: "Korean",
    },
    SCHEMA: {
        META: "Metadata about this file, such as its name and repository source",
        ENTRIES:
            "A node representing a media entry within the universe tree. It can be a root node, a series, a movie, or any related media.",
    },
} as const;
