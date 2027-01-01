"""Official ChasePaw packaging identity; never authorizes publication.

The bridge is published before rename. Both spellings are accepted only for
the same immutable GitHub.com repository ID in official CI. Synthetic updater
fixtures can intentionally model either spelling without claiming a real URL.
"""
import os

REPOSITORY_ID = '1516715242'
OLD_REPOSITORY = 'snowmanwa/CatCursor-Windows-rust'
NEW_REPOSITORY = 'snowmanwa/ChasePaw'
OFFICIAL_REPOSITORIES = (OLD_REPOSITORY, NEW_REPOSITORY)

def fixture_repository(slug):
    if slug not in OFFICIAL_REPOSITORIES:
        raise ValueError('Unrecognized ChasePaw repository name')
    return slug

def official_ci_repository(env):
    if env.get('GITHUB_SERVER_URL') != 'https://github.com':
        raise ValueError('Official packaging requires GitHub.com')
    if env.get('GITHUB_REPOSITORY_ID') != REPOSITORY_ID:
        raise ValueError('Official ChasePaw repository ID mismatch')
    return fixture_repository(env.get('GITHUB_REPOSITORY'))

if __name__ == '__main__':
    slug = official_ci_repository(os.environ)
    print(f'Official candidate repository {slug} (ID {REPOSITORY_ID})')
