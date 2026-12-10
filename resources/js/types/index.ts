export interface SharedUser {
    id: number;
    name: string;
    email: string;
    role: string;
}

export type SiteSettings = Record<string, string>;

export interface Category {
    id: number;
    name: string;
    slug: string;
    description: string | null;
}

export interface Post {
    id: number;
    title: string;
    slug: string;
    excerpt: string | null;
    body: string;
    cover: string | null;
    status: 'draft' | 'scheduled' | 'published';
    published_at: string | null;
    user?: SharedUser;
    category?: Category;
    tags?: Tag[];
    comments?: Comment[];
}

export interface Tag {
    id: number;
    name: string;
    slug: string;
}

export interface Comment {
    id: number;
    author_name: string | null;
    body: string;
    status: 'pending' | 'approved' | 'rejected';
    created_at: string;
    post?: Post;
}
