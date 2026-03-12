# @req FR-DATA-001
def export_csv(user_id: int) -> str:
    """Export user data as CSV string."""
    return f"id,name\n{user_id},User"